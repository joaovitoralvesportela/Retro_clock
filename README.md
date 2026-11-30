🕒 RetroClock — Relógio Analógico Retrô

Um relógio analógico desenvolvido em Rust, com interface gráfica inspirada no visual clássico do Windows 95.

O projeto reproduz a estética dos antigos sistemas operacionais, trazendo elementos visuais característicos da época, como bordas em efeito 3D, tons de cinza, barra de título azul-marinho e um mostrador analógico acompanhado de data e horário digital.

Desenvolvido como material de estudo durante o curso de Análise e Desenvolvimento de Sistemas (ADS), com o objetivo de praticar conceitos da linguagem Rust e desenvolvimento de interfaces gráficas.

🖥️ Prévia do projeto

<!-- Adicione aqui uma captura de tela do aplicativo -->

RetroClock

✨ Funcionalidades
🕰️ Relógio analógico com atualização em tempo real.
⏱️ Ponteiros de horas, minutos e segundos.
📅 Exibição de data e horário no formato digital.
🎨 Interface inspirada no Windows 95.
🪟 Bordas com efeito de relevo 3D, simulando os componentes visuais da época.
📐 Interface adaptável ao redimensionamento da janela.
🔄 Atualização automática do mostrador a cada 250 milissegundos.
🛠️ Tecnologias utilizadas
Rust — Linguagem de programação utilizada no desenvolvimento.
egui — Biblioteca para criação da interface gráfica.
eframe — Framework responsável pela execução da aplicação nativa.
Chrono — Biblioteca utilizada para obter e manipular data e horário.
📂 Estrutura do projeto
text
RetroClock/
│
├── src/
│   └── main.rs
│
├── assets/
│   └── retroclock.png
│
├── Cargo.toml
├── Cargo.lock
└── README.md

🚀 Como executar o projeto
Pré-requisitos

Antes de executar, é necessário ter instalado:

Rust
Cargo (gerenciador de pacotes do Rust, instalado junto com a toolchain).
1. Clone o repositório
bash
git clone https://github.com/joaovitoralvesportela/RetroClock.git

2. Entre na pasta do projeto
bash
cd RetroClock

3. Execute a aplicação
bash
cargo run


O Cargo irá baixar as dependências necessárias, compilar o projeto e iniciar a aplicação.

📚 Objetivo educacional

Este projeto foi desenvolvido como parte dos meus estudos no curso de Análise e Desenvolvimento de Sistemas, com o auxílio do Claude durante o processo de desenvolvimento.

A proposta foi explorar conceitos importantes da linguagem Rust e compreender como funciona a construção de aplicações desktop com interfaces gráficas.

Durante o desenvolvimento, foram praticados conceitos como:

Estruturas e funções em Rust.
Manipulação de data e horário.
Uso de bibliotecas e dependências externas.
Desenho de elementos gráficos utilizando Painter.
Coordenadas, ângulos e cálculos matemáticos para posicionamento dos ponteiros.
Organização e separação de funções auxiliares.
Atualização contínua da interface gráfica.
🎨 Inspiração visual

A interface foi inspirada no visual clássico do Microsoft Windows 95, especialmente nos elementos de interface que marcaram os sistemas operacionais dos anos 90.

A intenção foi combinar uma aplicação simples e funcional com uma estética nostálgica, remetendo à experiência de utilizar os computadores daquela época.

👨‍💻 Autor

Desenvolvido como projeto de estudo por um estudante de Análise e Desenvolvimento de Sistemas (ADS).

Tecnologia principal: Rust 🦀

⭐ Se você gostou do projeto, considere deixar uma estrela no repositório!
