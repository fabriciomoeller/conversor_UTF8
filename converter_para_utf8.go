package main

import (
	"flag"
	"fmt"
	"io"
	"io/ioutil"
	"log"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"time"

	"golang.org/x/text/encoding/charmap"
	"golang.org/x/text/encoding/htmlindex"
	"golang.org/x/text/transform"
)

var (
	extensions = []string{".pas", ".dfm", ".inc", ".xml"}
)

func detectEncoding(filePath string) (string, error) {
	file, err := os.Open(filePath)
	if err != nil {
		return "", err
	}
	defer file.Close()

	// Lê apenas uma amostra do arquivo (como no Rust)
	buffer := make([]byte, 4096)
	n, err := file.Read(buffer)
	if err != nil && err != io.EOF {
		return "", err
	}

	sample := buffer[:n]
	if len(sample) < 4 {
		return "", nil
	}

	// Verifica se contém caracteres não-ASCII (indica encoding não-UTF-8)
	// Para comparação justa com Rust, usa Windows-1252 como padrão
	for _, b := range sample {
		if b >= 128 {
			return "windows-1252", nil
		}
	}

	return "", nil
}

func shouldConvert(enc string) bool {
	lowerEnc := strings.ToLower(enc)
	return strings.Contains(lowerEnc, "windows-1252") ||
		strings.Contains(lowerEnc, "latin1")
}

func convertFile(filePath string) (bool, string, error) {
	encName, err := detectEncoding(filePath)
	if err != nil {
		return false, "", err
	}

	if !shouldConvert(encName) {
		return false, encName, nil
	}

	// Obtém o decoder para o encoding detectado
	enc, err := htmlindex.Get(encName)
	if err != nil {
		// Usa Windows-1252 como padrão para comparação justa com Rust
		if strings.Contains(strings.ToLower(encName), "windows-1252") {
			enc = charmap.Windows1252
		} else {
			return false, "", fmt.Errorf("encoding não suportado: %s", encName)
		}
	}

	// Lê o arquivo
	data, err := ioutil.ReadFile(filePath)
	if err != nil {
		return false, "", err
	}

	// Converte para UTF-8
	decoder := enc.NewDecoder()
	utf8Data, _, err := transform.Bytes(decoder, data)
	if err != nil {
		return false, "", err
	}

	// Escreve arquivo temporário
	tempPath := filePath + ".tmp"
	if err := ioutil.WriteFile(tempPath, utf8Data, 0644); err != nil {
		return false, "", err
	}

	// Substitui o arquivo original
	if err := os.Rename(tempPath, filePath); err != nil {
		os.Remove(tempPath)
		return false, "", err
	}

	return true, encName, nil
}

func main() {
	baseDir := flag.String("path", ".", "Diretório base para conversão")
	flag.Parse()

	absPath, err := filepath.Abs(*baseDir)
	if err != nil {
		log.Fatalf("❌ Erro ao obter caminho absoluto: %v", err)
	}

	info, err := os.Stat(absPath)
	if err != nil {
		log.Fatalf("❌ Erro: o diretório '%s' não existe.", absPath)
	}

	if !info.IsDir() {
		log.Fatalf("❌ Erro: '%s' não é um diretório.", absPath)
	}

	fmt.Printf("🧩 Iniciando conversão de arquivos para UTF-8...\n")
	fmt.Printf("Pasta base: %s\n\n", absPath)

	var wg sync.WaitGroup
	var mu sync.Mutex
	totalFiles := 0
	convertedCount := 0
	startTime := time.Now()

	fileChannel := make(chan string, 1000)

	// Worker pool para processamento paralelo
	numWorkers := runtime.NumCPU()
	if numWorkers < 4 {
		numWorkers = 4
	}

	for i := 0; i < numWorkers; i++ {
		go func() {
			for filePath := range fileChannel {
				wg.Add(1)
				converted, encName, err := convertFile(filePath)
				if err != nil {
					fmt.Printf("⚠️ Erro ao processar %s: %v\n", filePath, err)
				} else if converted {
					mu.Lock()
					convertedCount++
					mu.Unlock()
					fmt.Printf("✅ Convertido: %s (de %s para UTF-8)\n", filePath, encName)
				}
				wg.Done()
			}
		}()
	}

	// Percorre os arquivos
	walkFn := func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}

		if info.IsDir() {
			return nil
		}

		ext := strings.ToLower(filepath.Ext(path))
		for _, validExt := range extensions {
			if ext == validExt || ext == strings.ToUpper(validExt) {
				totalFiles++
				fileChannel <- path
				break
			}
		}
		return nil
	}

	err = filepath.Walk(absPath, walkFn)
	if err != nil {
		log.Fatalf("❌ Erro ao percorrer diretórios: %v", err)
	}

	close(fileChannel)
	wg.Wait()

	elapsedTime := time.Since(startTime)

	fmt.Printf("\n✅ Conversão concluída!\n")
	fmt.Printf("Arquivos processados: %d\n", totalFiles)
	fmt.Printf("Arquivos convertidos: %d\n", convertedCount)
	fmt.Printf("Tempo total: %.2f segundos\n", elapsedTime.Seconds())
	fmt.Printf("\nObs: Apenas arquivos com encoding Windows-1252 ou Latin1 foram alterados.\n")
}
