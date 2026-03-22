# Promptify - Configuração Completa

## Resumo do Projeto

**Promptify** é uma ferramenta CLI sofisticada em Rust para gerenciar e executar prompts para LLMs (ChatGPT, Claude, etc). É um projeto muito solicitado no GitHub que combina:

- Alta performance (escrito em Rust)
- Interface CLI intuitiva com clap
- Armazenamento robusto em YAML
- Sistema de templates com variáveis
- Versionamento automático
- Testes abrangentes

## Estrutura do Projeto

```
promptify/
├── src/
│   ├── main.rs              # Ponto de entrada da aplicação
│   ├── lib.rs               # Raiz da biblioteca
│   ├── cli/mod.rs           # Interface CLI (clap) - 180+ linhas
│   ├── prompt/mod.rs        # Modelo de prompts - 130+ linhas
│   ├── storage/mod.rs       # Gerenciamento de armazenamento - 140+ linhas
│   ├── config.rs            # Configuração da aplicação
│   └── error.rs             # Tipos de erro customizados
├── examples/
│   └── code_reviewer.yaml   # Exemplo de prompt em YAML
├── tests/                   # Testes de integração
├── Cargo.toml               # Dependências e configuração
├── README.md                # Documentação completa com exemplos
├── DEVELOPMENT.md           # Guia detalhado de desenvolvimento
├── CONTRIBUTING.md          # Guia de contribuição
├── CHANGELOG.md             # Histórico de mudanças
├── LICENSE                  # Licença MIT
├── dev.sh                   # Script helper para desenvolvimento
└── .gitignore               # Arquivos ignorados pelo Git
```

## Como Começar

### Pré-requisitos
Você precisa instalar Rust. Visite https://rustup.rs/ e execute o instalador.

### Compilar o Projeto
```bash
cd "c:\Users\Gab\Desktop\projeto"
cargo build
```

### Executar Testes
```bash
cargo test
```

### Executar a Aplicação
```bash
# Ver ajuda
cargo run -- --help

# Listar prompts
cargo run -- list

# Criar um prompt
cargo run -- create meu-prompt --description "Meu primeiro prompt"

# Renderizar com variáveis
cargo run -- render meu-prompt --var nome="João"
```

## Funcionalidades Implementadas

### Comandos CLI
1. **create** - Criar novo prompt
2. **list** - Listar todos os prompts
3. **show** - Exibir prompt específico
4. **edit** - Editar prompt existente
5. **delete** - Deletar prompt
6. **search** - Buscar prompts
7. **render** - Renderizar com variáveis
8. **init** - Inicializar configuração
9. **config** - Mostrar configuração

### Funcionalidades Avançadas
-  Templates com variáveis `{{variable}}`
-  Sistema de tags para organização
-  Versionamento automático
-  Armazenamento persistente em YAML
-  Saída colorida no terminal
-  Gerenciamento de configuração

## Dependências Principais

- **clap** (4.4) - Parser de argumentos CLI
- **serde/serde_yaml** (1.0/0.9) - Serialização YAML
- **tokio** (1.35) - Runtime async
- **colored** (2.1) - Cores no terminal
- **uuid** (1.6) - IDs únicos
- **chrono** (0.4) - Timestamps

## Testes

O projeto inclui testes unitários para:
- Criação e renderização de prompts
- Armazenamento e recuperação
- Busca e filtragem
- Manipulação de variáveis

Execute com:
```bash
cargo test
cargo test -- --nocapture  # com output
```

## Documentação

- `README.md` - Guia de usuário e exemplos
- `DEVELOPMENT.md` - Guia técnico para desenvolvedores
- `CONTRIBUTING.md` - Como contribuir
- Code comments - Documentação inline

## Desenvolvimento

### Script Helper
```bash
./dev.sh build      # Compilar
./dev.sh test       # Testes
./dev.sh fmt        # Formatar
./dev.sh clippy     # Linter
./dev.sh release    # Build otimizado
```

### Verificação de Qualidade
```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo check
```

## Próximos Passos

1. **Instale Rust**: https://rustup.rs/
2. **Compile o projeto**: `cargo build`
3. **Execute os testes**: `cargo test`
4. **Explore os comandos**: `cargo run -- --help`
5. **Leia a documentação**: Veja `README.md` e `DEVELOPMENT.md`

## Ideias para Expandir

- Integração com APIs de LLMs (OpenAI, Claude)
- Dashboard web
- Marketplace de prompts compartilhados
- Templating avançado (Handlebars)
- Processamento em batch
- Sincronização em nuvem
- Colaboração em equipe

## Licença

MIT - Veja o arquivo `LICENSE` para detalhes

---

**Promptify está pronto para desenvolvimento!**

Qualquer dúvida, verifique a documentação ou os exemplos no diretório `examples/`.
