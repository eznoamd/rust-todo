## Todo — Aprendizado de Rust

### Sobre
-----

Este é um projeto simples em Rust criado como material de estudo para aprender os conceitos básicos da linguagem. O objetivo não é ser um produto pronto para produção, e sim um objeto de estudo prório: estrutura do projeto, módulos, tipos, leitura/escrita simples e fluxo básico de execução.

### Funcionalidades (exemplo)
---------------------

- Gerenciamento simples de tarefas (CRUD básico)
- Persistência mínima via armazenamento local (ex.: arquivo JSON)
- Interface de linha de comando simples para testar fluxos

### Estrutura do projeto
--------------------

- Cargo.toml: definição de dependências e metadados do pacote
- src/main.rs: ponto de entrada do aplicativo
- src/models.rs: definições de tipos e modelos (por exemplo, `Task`)
- src/service.rs: lógica de negócio (CRUD e operações)
- src/storage.rs: leitura/escrita persistente (ex.: JSON)

### Requisitos
---------

- Rust (toolchain) instalado. Recomenda-se a versão estável mais recente.

### Como rodar
----
### Execução com Cargo

Possui duas opções de como rodar o projeto, sendo via executavel e cargo.

 Com cargo, no diretório do projeto, execute:

```bash
cargo build
cargo run -- <args>
```

Isso compilará o projeto e executará a aplicação. O projeto expõe argumentos de linha de comando, passe-os após `cargo run --`.

A aplicação possui três subcomandos principais, sendo eles `list`, `new` e `done`.

#### 1. List
Mostra todas as suas tarefas criadas no json da aplicação.
```bash
 cargo run -- list
```
retorno:
```bash
[status] id - name
```


#### 2. New
Cria uma tarefa com status setado como false.
```bash
 cargo run -- new <name>
 ```

#### 3. Done
Seta em uma tarefa o status para true.
```bash
 cargo run -- Done <id>
 ```
----
### Execução com binario

Alternativamente pode ser executado o programa com o executavel via

```bash
cargo build --release
```

Indo até o subdiretório `./target/release` e ali estará o `todo` para ser executado.
Os subcomandos serão iguais ao via cargo, sendo eles:

```cmd
todo add <name>
todo list 
todo done <id>
```

### Objetivos de aprendizado
-----------------------

- Entender `cargo` e o ciclo editar/compilar/rodar
- Aprender a dividir código em módulos e arquivos
- Trabalhar com tipos compostos (`struct`, `enum`) e manipulação de coleções
- Fazer leitura/escrita simples (persistência básica)

