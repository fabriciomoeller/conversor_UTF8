# Conversor de Arquivos para UTF-8

Este projeto contém três implementações diferentes de um conversor de arquivos de text encoding (ISO-8859-1, Windows-1252, Latin1) para UTF-8, escritas em **Rust**, **Python** e **Go**.

## 📋 Funcionalidades

- ✅ Conversão automática de arquivos com encoding ISO-8859-1, Windows-1252 e Latin1 para UTF-8
- ✅ Processamento recursivo de diretórios
- ✅ Suporte a múltiplas extensões: `.pas`, `.dfm`, `.inc`, `.xml`
- ✅ Processamento paralelo para melhor performance
- ✅ Detecção automática de encoding
- ✅ Backup automático (arquivo temporário) durante a conversão
- ✅ Estatísticas de conversão detalhadas

## 🛠️ Compilação e Execução

### 🦀 Versão Rust (`converter_para_utf8.rs`)

#### Pré-requisitos
- Rust (instalar via [rustup.rs](https://rustup.rs/))
- Cargo (vem com Rust)

#### Compilação


**Linux (Nativo)**
```bash
# Gera executável otimizado em ./target/release/converter_rust
cargo build --release
```

**Windows (Cross-compilation a partir do Linux)**
Requer `mingw-w64` e target Rust.
```bash
# Instalar dependências (Debian/Ubuntu)
sudo apt-get install mingw-w64
rustup target add x86_64-pc-windows-gnu

# Compilar
cargo build --release --target x86_64-pc-windows-gnu
# O executável será gerado em: ./target/x86_64-pc-windows-gnu/release/converter_rust.exe
```

#### Execução
```bash
# Executar diretamente via cargo (modo debug)
cargo run [DIRETÓRIO]

# Executar binário compilado (modo release)
./target/release/converter_rust [DIRETÓRIO]

# Exemplos
cargo run .                    # Diretório atual
cargo run /caminho/para/pasta   # Diretório específico
```

#### Dependências (Cargo.toml)
```toml
[dependencies]
encoding_rs = "0.8"
walkdir = "2.0"
num_cpus = "1.0"
```

---

### 🐍 Versão Python (`converter_para_utf8.py`)

#### Pré-requisitos
- Python 3.6+ 
- pip (gerenciador de pacotes Python)

#### Instalação de Dependências
```bash
pip install chardet
# ou usando requirements.txt
pip install -r requirements.txt
```

#### Execução
```bash
# Tornar o script executável (Linux/macOS)
chmod +x converter_para_utf8.py

# Executar
python3 converter_para_utf8.py [DIRETÓRIO]
./converter_para_utf8.py [DIRETÓRIO]  # Se executável

# Exemplos
python3 converter_para_utf8.py .                    # Diretório atual
python3 converter_para_utf8.py /caminho/para/pasta  # Diretório específico
```

#### Dependências (requirements.txt)
```txt
chardet>=5.0.0
```

---

### 🐹 Versão Go (`converter_para_utf8.go`)

#### Pré-requisitos
- Go 1.16+ (instalar via [golang.org](https://golang.org/dl/))

#### Inicialização do Módulo (primeira vez)
```bash
go mod init converter
go mod tidy  # Baixa dependências automaticamente
```

#### Compilação
```bash
# Compilação simples
go build -o converter converter_para_utf8.go

# Compilação otimizada
go build -ldflags="-s -w" -o converter converter_para_utf8.go
```

#### Execução
```bash
# Executar diretamente
go run converter_para_utf8.go -path [DIRETÓRIO]

# Executar binário compilado
./converter -path [DIRETÓRIO]

# Exemplos
go run converter_para_utf8.go -path .                    # Diretório atual
go run converter_para_utf8.go -path /caminho/para/pasta  # Diretório específico
./converter -path .                                      # Usando binário
```

#### Dependências (go.mod)
```go
module converter

go 1.21

require golang.org/x/text v0.14.0
```

---

## 📊 Comparação de Performance

| Linguagem | Velocidade | Uso de Memória | Tamanho do Executável |
|-----------|------------|----------------|----------------------|
| **Rust**  | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐     | ⭐⭐⭐⭐           |
| **Go**    | ⭐⭐⭐⭐   | ⭐⭐⭐⭐       | ⭐⭐⭐             |
| **Python**| ⭐⭐⭐     | ⭐⭐⭐         | ⭐⭐⭐⭐⭐         |

## 🚀 Exemplos de Uso

### Estrutura de Diretório de Exemplo
```
projeto/
├── src/
│   ├── main.pas
│   ├── form.dfm
│   └── utils.inc
├── config/
│   └── settings.xml
└── docs/
    └── readme.txt
```

### Execução em Diferentes Cenários

```bash
# Rust - Conversão do diretório atual
cargo run .

# Python - Conversão de projeto específico
python3 converter_para_utf8.py /home/user/projeto

# Go - Conversão com path específico
go run converter_para_utf8.go -path /home/user/projeto
```

### Saída Esperada
```
🧩 Iniciando conversão de arquivos para UTF-8...
Pasta base: /home/user/projeto

✅ Convertido: /home/user/projeto/src/main.pas (de windows-1252 para UTF-8)
✅ Convertido: /home/user/projeto/src/form.dfm (de iso-8859-1 para UTF-8)
✅ Convertido: /home/user/projeto/config/settings.xml (de windows-1252 para UTF-8)

✅ Conversão concluída!
Arquivos processados: 5
Arquivos convertidos: 3
Tempo total: 0.15 segundos

Obs: Apenas arquivos com encoding ISO-8859-1, Windows-1252 ou Latin1 foram alterados.
```

## ⚠️ Notas Importantes

1. **Backup**: O script cria arquivos temporários durante a conversão para garantir segurança
2. **Extensões**: Apenas arquivos com extensões `.pas`, `.dfm`, `.inc`, `.xml` são processados
3. **Encoding**: Apenas arquivos detectados como ISO-8859-1, Windows-1252 ou Latin1 são convertidos
4. **Performance**: Todas as versões usam processamento paralelo para otimizar velocidade

## 🐛 Solução de Problemas

### Erro de Permissão (Linux/macOS)
```bash
chmod +x converter_para_utf8.py  # Python
chmod +x converter               # Go (após compilação)
```

### Dependências Não Encontradas

**Python:**
```bash
pip install --upgrade pip
pip install chardet
```

**Go:**
```bash
go mod download
go mod tidy
```

**Rust:**
```bash
cargo update
```

### Erro de Encoding
Se houver problemas com detecção de encoding, verifique se os arquivos realmente contêm caracteres não-ASCII. O conversor só processa arquivos que necessitam conversão.

## 📝 Licença

Este projeto é fornecido como exemplo educacional. Use conforme necessário.

---

**Desenvolvido com ❤️ em Rust, Python e Go**
