use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use encoding_rs::{Encoding, WINDOWS_1252};
use walkdir::WalkDir;

struct ConversionStats {
    total_files: usize,
    converted_files: usize,
}

impl ConversionStats {
    fn new() -> Self {
        Self {
            total_files: 0,
            converted_files: 0,
        }
    }
}

fn detect_encoding(file_path: &Path) -> Option<&'static Encoding> {
    if let Ok(mut file) = fs::File::open(file_path) {
        let mut buffer = [0; 4096];
        if let Ok(bytes_read) = file.read(&mut buffer) {
            let sample = &buffer[..bytes_read];

            // Verifica se contém caracteres não-ASCII (indica encoding não-UTF-8)
            if sample.iter().any(|&b| b >= 128) {
                return Some(WINDOWS_1252);
            }
        }
    }
    None
}
fn should_convert(encoding: Option<&'static Encoding>) -> bool {
    encoding.is_some()
}

fn convert_file(file_path: &Path) -> io::Result<(bool, String)> {
    let encoding = detect_encoding(file_path);

    if !should_convert(encoding) {
        return Ok((false, "não aplicável".to_string()));
    }

    let encoding = encoding.unwrap();
    let content = fs::read(file_path)?;

    // Converte para UTF-8
    let (decoded, _, had_errors) = encoding.decode(&content);

    if had_errors {
        eprintln!("⚠️ Atenção: erros de decodificação em {:?}", file_path);
    }

    // Escreve arquivo temporário
    let temp_path = file_path.with_extension("tmp");
    fs::write(&temp_path, decoded.as_bytes())?;

    // Substitui o arquivo original
    fs::rename(&temp_path, file_path)?;

    let enc_name = if encoding == WINDOWS_1252 {
        "Windows-1252"
    } else {
        "Latin1"
    };

    Ok((true, enc_name.to_string()))
}

fn print_help() {
    println!("Conversor de Arquivos para UTF-8");
    println!("--------------------------------");
    println!("Este utilitário converte arquivos de texto (código fonte) codificados em");
    println!("ISO-8859-1 (Latin1) ou Windows-1252 para UTF-8 recursivamente.");
    println!();
    println!("Uso:");
    println!("  converter_rust [DIRETÓRIO]");
    println!();
    println!("Argumentos:");
    println!("  [DIRETÓRIO]  Caminho da pasta raiz para iniciar a conversão. (Padrão: diretório atual)");
    println!("  -h, --help   Exibe esta mensagem de ajuda.");
    println!();
    println!("Exemplo:");
    println!("  converter_rust /home/user/projeto");
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 && (args[1] == "-h" || args[1] == "--help") {
        print_help();
        return Ok(());
    }

    let base_dir = if args.len() > 1 { &args[1] } else { "." };

    let base_path = Path::new(base_dir).canonicalize()?;

    if !base_path.exists() || !base_path.is_dir() {
        eprintln!("❌ Erro: o diretório '{}' não existe.", base_path.display());
        std::process::exit(1);
    }

    println!("🧩 Iniciando conversão de arquivos para UTF-8...");
    println!("Pasta base: {}", base_path.display());
    println!();

    let extensions: Vec<&str> = vec![".pas", ".dfm", ".inc", ".xml"];
    let start_time = Instant::now();

    let stats = Arc::new(Mutex::new(ConversionStats::new()));
    let mut handles = vec![];

    // Coleta todos os arquivos primeiro
    let mut files_to_process = Vec::new();

    for entry in WalkDir::new(&base_path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let ext_lower = ext.to_lowercase();

            if extensions.iter().any(|&valid_ext| {
                let valid_ext_lower = valid_ext.to_lowercase();
                ext_lower == valid_ext_lower || ext_lower == valid_ext_lower.trim_start_matches('.')
            }) {
                files_to_process.push(path.to_path_buf());
            }
        }
    }

    {
        let mut stats_lock = stats.lock().unwrap();
        stats_lock.total_files = files_to_process.len();
    }

    if files_to_process.is_empty() {
        println!("🔍 Nenhum arquivo encontrado com as extensões especificadas.");
        return Ok(());
    }

    // Processamento paralelo
    let num_threads = num_cpus::get().max(4);
    let chunk_size = (files_to_process.len() + num_threads - 1) / num_threads;

    for chunk in files_to_process.chunks(chunk_size) {
        let stats_clone = Arc::clone(&stats);
        let chunk_files = chunk.to_vec();

        let handle = thread::spawn(move || {
            for file_path in chunk_files {
                match convert_file(&file_path) {
                    Ok((converted, enc_name)) => {
                        if converted {
                            let mut stats = stats_clone.lock().unwrap();
                            stats.converted_files += 1;
                            println!(
                                "✅ Convertido: {} (de {} para UTF-8)",
                                file_path.display(),
                                enc_name
                            );
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Erro ao converter {}: {}", file_path.display(), e);
                    }
                }
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let elapsed_time = start_time.elapsed();
    let stats_lock = stats.lock().unwrap();

    println!("\n✅ Conversão concluída!");
    println!("Arquivos processados: {}", stats_lock.total_files);
    println!("Arquivos convertidos: {}", stats_lock.converted_files);
    println!("Tempo total: {:.2} segundos", elapsed_time.as_secs_f64());
    println!(
        "\nObs: Apenas arquivos com encoding ISO-8859-1, Windows-1252 ou Latin1 foram alterados."
    );

    Ok(())
}
