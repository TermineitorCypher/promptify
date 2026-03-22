# Promptify

**Uma ferramenta CLI de alta performance para gerenciar, versionar e executar prompts para LLMs**

Promptify é uma ferramenta de linha de comando projetada para desenvolvedores e engenheiros de prompts que desejam organizar, controlar versões e gerenciar eficientemente seus prompts para LLMs (ChatGPT, Claude, etc). Desenvolvida em Rust para velocidade e confiabilidade.

## Funcionalidades

- **Gerenciamento de Prompts**: Criar, editar, deletar e organizar prompts
- **Sistema de Tags**: Organize prompts com tags flexíveis
- **Controle de Versão**: Versionamento automático a cada atualização
- **Variáveis de Template**: Use a sintaxe `{{variable}}` para prompts dinâmicos
- **Busca**: Encontre prompts por nome, descrição ou tags
- **Armazenamento YAML**: Formato legível para fácil controle de versão com Git
- **Alta Performance**: Desenvolvida em Rust para velocidade e baixo consumo de memória
- **Saída CLI Rica**: Saída colorida com comandos claros e intuitivos

## Instalação

### Do Código Fonte

#### Pré-requisitos
- Rust 1.70 ou superior ([Instalar Rust](https://rustup.rs/))
- Cargo (vem com Rust)

#### Compilação

```bash
git clone https://github.com/TermineitorCypher/promptify.git
cd promptify
cargo build --release
```

O binário estará disponível em `target/release/promptify`

### Adicionar ao PATH

```bash
# Em Linux/macOS
export PATH="$PATH:$(pwd)/target/release"

# Em Windows
set PATH=%PATH%;%CD%\target\release
```

## Início Rápido

### Inicializar Configuração

```bash
promptify init
```

Isto cria um arquivo de configuração em `~/.config/promptify/config.yaml`

### Criar Seu Primeiro Prompt

```bash
promptify create "resumir" \
  --description "Resumir texto em pontos-chave" \
  --tags "resumo" "ia"
```

Depois edite o conteúdo do prompt interativamente ou de um arquivo:

```bash
promptify edit "resumir" --content "Por favor, resuma o seguinte texto em 3 pontos principais:\n\n{{texto}}"
```

### Listar Todos os Prompts

```bash
promptify list
```

### Mostrar um Prompt Específico

```bash
promptify show resumir
```

### Usar Variáveis de Template

```bash
promptify render resumir --var texto="Seu texto aqui para resumir"
```

### Buscar Prompts

```bash
promptify search "resumo"
```

### Deletar um Prompt

```bash
promptify delete resumir --force
```

## Exemplos de Uso

### Exemplo 1: Prompt de Revisão de Código

```bash
promptify create "code-review" \
  --description "Revisar código para boas práticas e segurança"
```

Conteúdo:
```
Você é um revisor de código experiente. Por favor, revise o seguinte código {{linguagem}}:

{{codigo}}

Forneça feedback sobre:
1. Qualidade e legibilidade do código
2. Preocupações de segurança
3. Melhorias de performance
4. Violações de boas práticas
```

Uso:
```bash
promptify render code-review --var linguagem=Python --var codigo="$(cat meu_codigo.py)"
```

### Exemplo 2: Prompt de Geração de Conteúdo

```bash
promptify create "blog-post" \
  --description "Gerar outline de post de blog" \
  --tags "escrita" "conteudo"
```

Conteúdo:
```
Crie um outline detalhado para um post de blog sobre {{topico}}.

Público-alvo: {{publico}}
Comprimento: {{comprimento}} palavras
Tom: {{tom}}

Forneça um outline estruturado com seções principais e subseções.
```

Uso:
```bash
promptify render blog-post \
  --var topico="Programação em Rust" \
  --var publico="Iniciantes" \
  --var comprimento="2000" \
  --var tom="Educacional"
```

## Configuração

Promptify armazena configurações em `~/.config/promptify/config.yaml`:

```yaml
prompts_dir: ~/.config/promptify/prompts
default_provider: openai
colors: true
log_level: info
api_keys:
  openai: sk-...
  anthropic: sk-ant-...
```

Visualize sua configuração atual:

```bash
promptify config
```

## Estrutura do Projeto

```
promptify/
├── src/
│   ├── main.rs          # Ponto de entrada
│   ├── lib.rs           # Raiz da biblioteca
│   ├── cli/             # Manipulação de comandos CLI
│   ├── prompt/          # Modelo e lógica de prompts
│   ├── storage/         # Operações de armazenamento
│   ├── config.rs        # Gerenciamento de configuração
│   └── error.rs         # Tipos de erro
├── Cargo.toml           # Configuração do projeto
├── README.md            # Este arquivo
└── tests/               # Testes de integração
```

## Referência de Comandos

### Comandos Principais

| Comando | Descrição |
|---------|-----------|
| `create` | Criar um novo prompt |
| `list` | Listar todos os prompts com filtragem opcional |
| `show` | Exibir um prompt específico |
| `edit` | Modificar um prompt existente |
| `delete` | Remover um prompt |
| `search` | Encontrar prompts por consulta |
| `render` | Renderizar um prompt com variáveis |
| `init` | Inicializar configuração |
| `config` | Mostrar configuração atual |

### Flags Globais

- `--no-color` - Desabilitar saída colorida
- `--log-level` - Definir verbosidade (debug, info, warn, error)

## Desenvolvimento

### Compilar

```bash
cargo build
```

### Executar Testes

```bash
cargo test
```

### Executar com Saída de Debug

```bash
RUST_LOG=debug cargo run
```

### Formatar Código

```bash
cargo fmt
```

### Verificar Código

```bash
cargo check
```

### Lint

```bash
cargo clippy
```

## Performance

Promptify é otimizado para velocidade:

- **Tamanho do Binário**: ~10MB (build release)
- **Tempo de Inicialização**: <10ms
- **Uso de Memória**: <5MB
- **Compilado com**: LTO ativado, otimizado para release

## Contribuindo

Contribuições são bem-vindas! Por favor:

1. Faça um fork do repositório
2. Crie uma branch de funcionalidade (`git checkout -b feature/minha-funcionalidade`)
3. Faça commit das mudanças (`git commit -am 'Adicionar minha funcionalidade'`)
4. Faça push para a branch (`git push origin feature/minha-funcionalidade`)
5. Crie um Pull Request

## Roadmap

- [ ] Integração com APIs de LLMs (OpenAI, Anthropic, etc)
- [ ] Dashboard UI web
- [ ] Marketplace de prompts para compartilhamento
- [ ] Templating avançado (Handlebars, Jinja2)
- [ ] Processamento em batch
- [ ] Integração com histórico Git
- [ ] Recursos de colaboração em equipe
- [ ] Sincronização em nuvem

## Licença

Licença MIT - veja o arquivo [LICENSE](LICENSE) para detalhes

## Suporte

- Documentação: [Wiki](https://github.com/TermineitorCypher/promptify/wiki)
- Reportar Issues: [Issue Tracker](https://github.com/TermineitorCypher/promptify/issues)
- Discussões: [Discussions](https://github.com/TermineitorCypher/promptify/discussions)

## Autor

Criado com dedicação por TermineitorCypher

---

**Feito com Rust para Velocidade e Segurança**
