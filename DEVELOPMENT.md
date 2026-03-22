# Guia de Desenvolvimento

Este guia fornece informações detalhadas para desenvolvedores que trabalham no Promptify.

## Arquitetura do Projeto

```
promptify/
├── src/
│   ├── main.rs           # Entry point, CLI bootstrap
│   ├── lib.rs            # Main library exports
│   ├── cli/
│   │   └── mod.rs        # CLI commands and handlers
│   ├── prompt/
│   │   └── mod.rs        # Prompt data structure and logic
│   ├── storage/
│   │   └── mod.rs        # File storage operations
│   ├── config.rs         # Configuration management
│   └── error.rs          # Custom error types
├── tests/                # Integration tests
└── examples/             # Example prompts
```

## Visão Geral dos Módulos

### `cli/mod.rs`
- Define estrutura CLI usando Clap
- Implementa manipuladores de comandos
- Gerencia interação com usuário e formatação de saída
- Usa crate `colored` para saída de terminal rico

### `prompt/mod.rs`
- `Prompt` struct: Modelo de prompt principal
- `Variable` struct: Definições de variável de template
- Renderização de template com substituição de variáveis
- Gerenciamento de versão

### `storage/mod.rs`
- `PromptStorage` struct: Gerenciador de armazenamento baseado em arquivo
- Serialização/desserialização YAML
- Operações de arquivo (criar, ler, atualizar, deletar)
- Funcionalidade de busca e filtragem

### `config.rs`
- `Config` struct: Configuração da aplicação
- Gerenciamento do arquivo de configuração (carregar/salvar)
- Valores padrão e caminhos de diretório

### `error.rs`
- Tipos de erro customizados usando `thiserror`
- Apelido de tipo `Result<T>` para consistência
- Mensagens de erro abrangentes

## Compilação e Testes

### Compilação Local
```bash
cargo build
```

### Compilação Release
```bash
cargo build --release
```

O binário release será compacto (~10MB) com otimizações ativadas.

### Executando Testes
```bash
# Executar todos os testes
cargo test

# Executar testes de módulo específico
cargo test prompt

# Executar teste específico
cargo test test_prompt_rendering

# Executar com saída
cargo test -- --nocapture

# Executar com stacktrace em caso de pânico
RUST_BACKTRACE=1 cargo test
```

### Verificando Qualidade do Código
```bash
# Verificar formatação
cargo fmt -- --check

# Formatar e corrigir
cargo fmt

# Avisos do Clippy
cargo clippy -- -D warnings

# Verificação completa sem compilar
cargo check
```

## Adicionando Novos Comandos

Para adicionar um novo comando CLI:

1. Adicionar variável ao enum `Commands` em `src/cli/mod.rs`:
```rust
#[derive(Subcommand)]
pub enum Commands {
    // ... comandos existentes ...
    
    #[command(about = "Meu novo comando")]
    MeuComando {
        #[arg(value_name = "NOME")]
        nome: String,
    },
}
```

2. Adicionar função manipuladora:
```rust
fn handle_meu_comando(storage: &PromptStorage, nome: &str) -> Result<()> {
    // Implementação
    Ok(())
}
```

3. Adicionar caso em `execute_command`:
```rust
Commands::MeuComando { nome } => handle_meu_comando(&storage, &nome)?,
```

## Adicionando Novos Campos de Prompt

Para adicionar campos ao struct `Prompt`:

1. Adicionar campo a `Prompt` em `src/prompt/mod.rs`:
```rust
pub struct Prompt {
    // ... campos existentes ...
    pub meu_campo: String,
}
```

2. Adicionar atributo serde se necessário:
```rust
#[serde(default)]
pub meu_campo: String,
```

3. Atualizar `Prompt::new()` com valor padrão
4. Atualizar testes
5. Atualizar `CHANGELOG.md`

## Gerenciamento de Dependências

Depências chave e seus propósitos:

- **clap**: Parser de argumentos CLI e estrutura de comando
- **serde/serde_yaml**: Serialização e suporte YAML
- **tokio**: Runtime assíncrono
- **colored**: Saída de cor de terminal
- **uuid**: Geração de identificador único
- **chrono**: Tratamento de timestamp
- **thiserror**: Derivação de tipo de erro

Para adicionar uma nova dependência:
```bash
cargo add package_name
```

## Estratégia de Teste

### Testes Unitários
Localizados em módulos respectivos usando `#[cfg(test)]`:
- Testar funções individuais
- Usar arquivos temporários para testes de armazenamento
- Mock de dependências externas

### Testes de Integração
Localizados no diretório `tests/`:
- Testar workflows completos
- Testar CLI end-to-end

### Dados de Teste
Exemplos de prompts no diretório `examples/` para teste manual.

## Considerações de Performance

1. **Memória**: Prompts carregados sob demanda, não todos de uma vez
2. **E/S de Arquivo**: Usa formato YAML eficiente
3. **Compilação**: Usa LTO e codegen-units=1 em builds release
4. **Tamanho do Binário**: Símbolos removidos em build release

## Documentação

- Atualize `README.md` para mudanças de frente para usuário
- Atualize `CHANGELOG.md` para versões
- Adicione comentários de documentação (`///`) para itens públicos
- Inclua exemplos em comentários de documentação

## Processo de Release

1. Atualizar versão em `Cargo.toml`
2. Atualizar `CHANGELOG.md`
3. Executar testes: `cargo test`
4. Executar clippy: `cargo clippy`
5. Formatar: `cargo fmt`
6. Criar build release: `cargo build --release`
7. Marcar release: `git tag v0.x.x`
8. Push: `git push && git push --tags`

## Debug

### Habilitar Log de Debug
```bash
RUST_LOG=debug cargo run -- list
```

### Build de Debug
```bash
cargo build
./target/debug/promptify
```

### Profiling
```bash
# Gerar flamegraph (requer flamegraph)
cargo flamegraph
```

### Memory Profiling
```bash
# Usando valgrind (apenas Linux)
valgrind --tool=massif ./target/release/promptify list
```

## Configuração do IDE

### VS Code
1. Instalar extensão Rust Analyzer
2. Instalar CodeLLDB para debug
3. Extensões recomendadas:
   - rust-analyzer
   - Better TOML
   - Error Lens

### IntelliJ/CLion
1. Instalar plugin Rust
2. Configurar toolchain nas configurações
3. Usar debugger integrado

## Referência de Comandos Útel

```bash
# Verificar compilação sem compilar
cargo check

# Ver tamanho do pacote
cargo build --release && du -h target/release/promptify

# Limpar tudo
cargo clean

# Atualizar dependências
cargo update

# Verificar dependências desatualizadas
cargo outdated

# Gerar documentação
cargo doc --open

# Benchmark (requer benches)
cargo bench
```

## Resolução de Problemas

### "error: failed to authenticate"
Geralmente é um problema de Git/SSH. Verifique suas chaves SSH ou use clone HTTPS.

### "error: linker `cc` not found"
Instale compilador C:
- Ubuntu: `sudo apt install build-essential`
- macOS: `xcode-select --install`
- Windows: Instale Visual Studio Build Tools

### Testes falhando localmente
- Limpar cache: `cargo clean`
- Atualizar dependências: `cargo update`
- Verificar versão do Rust: `rustc --version`

## Recursos Adicionais

- [Rust Book](https://doc.rust-lang.org/book/)
- [Clap Documentation](https://docs.rs/clap/latest/clap/)
- [Serde Documentation](https://serde.rs/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
