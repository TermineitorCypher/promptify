# Contribuindo para o Promptify

Obrigado por seu interesse em contribuir para o Promptify! Bem-vindos contribuições da comunidade.

## Código de Conduta

Este projeto segue o Código de Conduta do Rust. Ao participar, você se compromete a cumprir este código.

## Comece

1. Faça um fork do repositório
2. Clone seu fork
3. Crie uma branch de funcionalidade (`git checkout -b feature/minha-funcionalidade`)
4. Faça suas alterações
5. Certifique-se de que os testes passam (`cargo test`)
6. Formate seu código (`cargo fmt`)
7. Verifique problemas (`cargo clippy`)
8. Faça commit das alterações (`git commit -am 'Adicionar minha funcionalidade'`)
9. Faça push para a branch (`git push origin feature/minha-funcionalidade`)
10. Crie um Pull Request

## Configuração de Desenvolvimento

### Pré-requisitos
- Rust 1.70 ou superior
- Git

### Instalação

```bash
git clone https://github.com/TermineitorCypher/promptify.git
cd promptify
```

### Fluxo de Desenvolvimento

```bash
# Compilar o projeto
cargo build

# Executar testes
cargo test

# Verificar qualidade do código
cargo clippy

# Formatar código
cargo fmt

# Executar o app
cargo run -- --help
```

## Padrões de Código

### Rustfmt
Todo código deve ser formatado com `rustfmt`:
```bash
cargo fmt
```

### Clippy
Todos os avisos do Clippy devem ser resolvidos:
```bash
cargo clippy -- -D warnings
```

### Testes
- Escreva testes para novas funcionalidades
- Certifique-se de que todos os testes passem antes de enviar um PR
- Aponte para >80% de cobertura de código

### Comentários
- Use comentários claros e descritivos
- Documente APIs públicas com comentários de documentação (`///`)
- Adicione exemplos em comentários de documentação quando útil

## Mensagens de Commit

Siga estas diretrizes para mensagens de commit:

- Use tempo presente ("Adicionar funcionalidade", não "Adicionei funcionalidade")
- Use modo imperativo ("Mover cursor para", não "Move cursor para")
- Limite a primeira linha a 72 caracteres
- Referencie issues quando aplicável

Exemplo:
```
Adicionar suporte para categorias de prompts

- Implementar struct Category
- Adicionar funcionalidade de filtro
- Atualizar CLI com comandos de categoria

Resolve #123
```

## Processo de Pull Request

1. Atualize o README.md com novas funcionalidades ou alterações
2. Certifique-se de que todos os testes passam
3. Atualize a documentação se necessário
4. Mantenha PRs focados em uma única funcionalidade ou correção de bug
5. Forneça uma descrição clara das alterações

## Reportando Bugs

Crie uma issue com:
- Título claro e descritivo
- Instruções de reprodução passo a passo
- Comportamento esperado vs comportamento real
- Seu ambiente (SO, versão do Rust, etc)
- Logs ou screenshots relevantes

## Solicitações de Funcionalidades

Envie solicitações de funcionalidades como issues com:
- Caso de uso claro
- Comportamento esperado
- Por que essa funcionalidade seria útil

## Dúvidas?

Sinta-se livre para abrir uma issue para perguntas ou discussões.

---

Obrigado por contribuir para o Promptify!
