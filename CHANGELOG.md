# Registro de Mudanças

Todas as mudanças notáveis para este projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
e este projeto segue [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-03-21

### Adicionado
- Lançamento inicial do Promptify
- CLI principal com comandos de gerenciamento de prompts
  - `create`: Criar novos prompts
  - `list`: Listar todos os prompts com filtragem opcional
  - `show`: Exibir detalhes de prompts específicos
  - `edit`: Modificar prompts existentes
  - `delete`: Remover prompts
  - `search`: Encontrar prompts por consulta
  - `render`: Renderizar prompts com variáveis de template
- Armazenamento de prompts baseado em YAML
- Suporte a variáveis de template com sintaxe `{{variable}}`
- Versionamento de prompts e rastreamento de timestamp
- Sistema de organização baseado em tags
- Gerenciamento de configuração
- Saída CLI colorida com crate `colored`
- Tratamento de erros abrangente
- Testes unitários para funcionalidades principais

### Planejado
- Integração com APIs de LLMs (OpenAI, Anthropic, etc)
- Dashboard UI web
- Marketplace de prompts para compartilhamento
- Templating avançado (Handlebars, Jinja2)
- Processamento em batch
- Integração com histórico Git
- Recursos de colaboração em equipe
- Sincronização em nuvem
