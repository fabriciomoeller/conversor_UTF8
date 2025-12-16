#!/usr/bin/env python3
"""
Script: converter_para_utf8.py
Autor: AI Assistant
Objetivo: Converter arquivos ISO-8859-1 para UTF-8 recursivamente
Uso: ./converter_para_utf8.py [CAMINHO]
Se nenhum caminho for informado, usa o diretório atual.
Extensões: .pas, .dfm, .inc, .xml
"""

import sys
import os
from pathlib import Path
import chardet
import shutil
from concurrent.futures import ThreadPoolExecutor, as_completed
import time

def detect_encoding(file_path):
    """Detecta o encoding do arquivo usando chardet."""
    try:
        with open(file_path, 'rb') as f:
            raw_data = f.read(8192)  # Lê apenas os primeiros 8KB para performance
            result = chardet.detect(raw_data)
            return result['encoding'].lower() if result['encoding'] else None
    except Exception as e:
        print(f"⚠️ Erro ao detectar encoding de {file_path}: {e}")
        return None

def should_convert(encoding):
    """Verifica se o encoding deve ser convertido."""
    if not encoding:
        return False
    iso_encodings = ['iso-8859-1', 'windows-1252', 'latin1', 'latin-1', 'cp1252']
    return any(enc in encoding.lower() for enc in iso_encodings)

def convert_file(file_path):
    """Converte um arquivo de ISO-8859-1 para UTF-8."""
    try:
        encoding = detect_encoding(file_path)
        if not should_convert(encoding):
            return False, file_path, encoding

        # Lê o arquivo completo com o encoding detectado
        with open(file_path, 'r', encoding=encoding, errors='ignore') as f:
            content = f.read()
        
        # Escreve de volta como UTF-8
        temp_path = f"{file_path}.tmp"
        with open(temp_path, 'w', encoding='utf-8', errors='replace') as f:
            f.write(content)
        
        # Substitui o arquivo original
        shutil.move(temp_path, file_path)
        return True, file_path, encoding
    except Exception as e:
        print(f"❌ Erro ao converter {file_path}: {e}")
        return False, file_path, None

def main():
    base_dir = sys.argv[1] if len(sys.argv) > 1 else '.'
    base_path = Path(base_dir).resolve()
    
    if not base_path.exists() or not base_path.is_dir():
        print(f"❌ Erro: o diretório '{base_path}' não existe.")
        sys.exit(1)
    
    print("🧩 Iniciando conversão de arquivos para UTF-8...")
    print(f"Pasta base: {base_path}")
    print()
    
    # Extensões para processar
    extensions = {'.pas', '.dfm', '.inc', '.xml'}
    
    # Coleta todos os arquivos
    files_to_process = []
    for ext in extensions:
        files_to_process.extend(base_path.rglob(f'*{ext}'))
        files_to_process.extend(base_path.rglob(f'*{ext.upper()}'))
    
    total_files = len(files_to_process)
    converted_count = 0
    
    if not files_to_process:
        print("🔍 Nenhum arquivo encontrado com as extensões especificadas.")
        return
    
    # Processamento paralelo para melhor performance
    start_time = time.time()
    
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as executor:
        future_to_file = {executor.submit(convert_file, str(file)): file for file in files_to_process}
        
        for future in as_completed(future_to_file):
            converted, file_path, encoding = future.result()
            if converted:
                converted_count += 1
                print(f"✅ Convertido: {file_path} (de {encoding} para UTF-8)")
    
    elapsed_time = time.time() - start_time
    
    print("\n✅ Conversão concluída!")
    print(f"Arquivos processados: {total_files}")
    print(f"Arquivos convertidos: {converted_count}")
    print(f"Tempo total: {elapsed_time:.2f} segundos")
    print("\nObs: Apenas arquivos com encoding ISO-8859-1, Windows-1252 ou Latin1 foram alterados.")

if __name__ == "__main__":
    main()
