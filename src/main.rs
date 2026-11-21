
/*
|======================================================|
|                                                      |
| -> Relógio analógico com estilo retrô windowns 95    |
| -> Analog clock with a Windows 95 retro style        |
|                                                      |
| -> OBS: Este programa foi desenvolvido com auxílo do |
| -> claude, fiz isso como material de estudo do curso |
| -> de análise e desenvolvimento de sistemas          |
|                                                      |
| Note: This program was developed with the assistance | 
| -> Claude; I created it as study material for my     | 
| -> Systems Analysis and Development course.          |
|                                                      |
|                                                      |
|======================================================|
*/

use std::{pin, time::Duration};

use chrono::Timelike;

use eframe::egui::{self, pos2, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke};

const CINZA: Color32 = Color32::from_rgb(192, 192, 192); // #C0C0C0 Referente a cor de fundo, cinza
const CINZA_CLARO: Color32 = Color32::from_rgb(223, 223, 223); // #DFDFDF
const CINZA_ESCURO: Color32 = Color32::from_rgb(128, 128, 128); // #808080
const BRANCO: Color32 = Color32::WHITE;
const PRETO: Color32 = Color32::BLACK;
const AZUL_MARINHO: Color32 = Color32::from_rgb(0, 0, 128); // #000080 (barra de título do Win95)

struct RelogioApp;

// Função principal

fn main() -> eframe::Result<()>{

    // Opções de janela: tamanho inicial e tamanho minimo
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 400.0]).with_min_inner_size([240.0, 300.0]),
        ..Default::default()
    }; // todo o resto fica com o valor padrão

    // Abre a janela e entrega o controle para o eframe
    // que passa a chamar 'update'

    eframe::run_native(
        "RetroClock", // titulo da janela
        opcoes,
        Box::new(|_cc| Ok(Box::new(RelogioApp))),
    )

}

// Loop do desenho na tela

// Para ser um aplicativo do eframe, nossa struct precisa implementar a função
// 'update' Ela roda sempre que a janela precisa ser redesenhada.

impl eframe::App for RelogioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame){
        // O egui só redesenha quando acontece algo(mouse e teclado)
        // Como o relógio muda sozinho, pedimos um novo desenho em 250 ms
        ctx.request_repaint_after(Duration::from_millis(250));

        // Um painel central que ocupa a jenla inteira, pintada 
        let moldura = egui::Frame::default().fill(CINZA);

        egui::CentralPanel::default().frame(moldura).show(ctx, |ui|{
            // Reservamos toda a área disponivel e pegamos um "pincel"(Painter)
            // Para desenhar nela, 'area' é o retângulo que podemos usar
            let (resposta, pintor) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());

            let area = resposta.rect;


            // Ler a hora e calcular as "As frações" de volta para cada ponteiro

            // 'Local::now()' = data e hora atuais com o fuso do computador

            let agora = chrono::Local::now();

            let segundos = agora.second() as f32; // 0..59
            let minutos = agora.minute() as f32 + segundos / 60.0; // 0.59.99
            let horas = (agora.hour() % 12) as f32 + minutos / 60.0; // 0.11.99

            // Fração da volta completa que cada ponteiro já andou(0.0 a 1.0)
            // 0.0 = apontado para cima (12) 0.25 para a direita
            let fracao_segundos = segundos / 60.0;
            let fracao_minutos = minutos / 60.0;
            let fracao_horas = horas / 12.0;

            // Dividir a janela em duas áreas

            desenhar_borda(&pintor, area, true);

            // Escolhe o retângulo 12px de cada lado(margem)
            let miolo = area.shrink(12.0);

            let altura_barra = 28.0;

            // Barra de status: a faixa de baixo
            let barra = Rect::from_min_max(
                pos2(miolo.left(), miolo.bottom() - altura_barra),
                miolo.right_bottom(),
            );

            // Mostrador: tudo o que sobre em cima, com 10 px de respiro
            let mostrador = Rect::from_min_max(
                miolo.left_top(),
                pos2(miolo.right(), barra.top() - 10.0),
            );

            // Os dois ficam 'afundados' (baixo relevo), como os campos do windowns 95
            desenhar_borda(&pintor, mostrador, false);
            desenhar_borda(&pintor, barra, false);


            // Desenhar o mostrador(círculo, marcações, números)

            let centro = mostrador.center();
            // O raio é metade do menor lado, menos uma folga
            // evita o raio negativo se a janela ficar minúscula
            let raio = (mostrador.width().min(mostrador.height()) / 2.0 - 14.0).max(10.0);

            // face branca com o contorno em preto
            pintor.circle_filled(centro, raio, BRANCO);
            pintor.circle_stroke(centro, raio, Stroke::new(2.0, PRETO));

            // 60 marcações: uma por minuto. De 5 em 5 as horas o ponto é maior
            for i in 0..60{
                let fracao = i as f32 / 60.0;
                let posicao = ponto_no_circulo(centro, raio * 0.92, fracao);

                if i % 5 == 0 {
                    pintor.circle_filled(posicao, 3.0, PRETO);
                } else {
                    pintor.circle_filled(posicao, 1.2, CINZA_ESCURO);
                }
            }

            // Os numéros de 1 até 12, um pouco mais para dentro das marcações
            let tamanho_fonte = (raio * 0.13).max(8.0);

            for hora in 1..=12 {
                let fracao = hora as f32 / 12.0;
                let posicao = ponto_no_circulo(centro, raio * 0.74, fracao);

                pintor.text(
                    posicao,
                    Align2::CENTER_CENTER, // centraliza o texto na posição
                    hora.to_string(),
                    FontId::proportional(tamanho_fonte),
                    PRETO,
                );

            }
            // Desenhar os ponteiros
            // do "mais baixo" até o "mais alto"

            // O ultimo a ser desenhado fica por cima dos outros
            desenhar_ponteiro(&pintor, centro, raio * 0.50, fracao_horas, 5.0, PRETO);
            desenhar_ponteiro(&pintor, centro, raio * 0.78, fracao_minutos, 3.0, PRETO);
            desenhar_ponteiro(&pintor, centro, raio * 0.85, fracao_segundos, 2.0, AZUL_MARINHO);

            // Um pino no meio para esconder a junção dos ponteiros
            pintor.circle_filled(centro, 4.0, PRETO);

            // Barra de status: Hora digital + data
            // %H = hora, %M = minuto, &S = segundos
            // %d = dia, %m = mes, %y = ano com 4 digitos

            let texto = agora.format("%H:%M:%S %d/%m/%Y").to_string();
            pintor.text(
                barra.center(),
                Align2::CENTER_CENTER,
                texto,
                FontId::monospace(14.0),
                PRETO,
            );
        });


    }
}

//=================================
//       Funções auxíliares
//=================================

fn ponto_no_circulo(centro: Pos2, raio: f32, fracao: f32) -> Pos2{
    // TAU é a volta completa em radiano (2 * pi = 6.2832)

    let angulo = fracao * std::f32::consts::TAU;

    pos2(
        centro.x + raio * angulo.sin(),
        centro.y - raio * angulo.cos(),
    )
}

// Desenha um ponteiro

fn desenhar_ponteiro(
    pintor: &Painter,
    centro: Pos2,
    comprimento: f32,
    fracao: f32,
    espessura: f32,
    cor: Color32,
) {
    let ponta = ponto_no_circulo(centro, comprimento, fracao);
    pintor.line_segment([centro, ponta], Stroke::new(espessura, cor));
}

// Desenha a borda 3d estilo windowns 95 ao redor de um retângulo

fn desenhar_borda(pintor: &Painter, area: Rect, elevado: bool){
    let (ext_claro, ext_escuro, int_claro, int_escuro) = if elevado {
        (BRANCO, PRETO, CINZA_CLARO, CINZA_ESCURO)
    } else {
        (CINZA_ESCURO, BRANCO, PRETO, CINZA_CLARO)
    };

    desenhar_moldura_em_1(pintor, area.shrink(0.5), ext_claro, ext_escuro);
    desenhar_moldura_em_1(pintor, area.shrink(1.5), int_claro, int_escuro);
}

// Desenha os 4 lados de um retângulo com 2 cores

fn desenhar_moldura_em_1(pintor: &Painter, r: Rect, cor_topo_esq: Color32, cor_base_dir: Color32){
    let claro = Stroke::new(1.0, cor_topo_esq);
    let escuro = Stroke::new(1.0, cor_base_dir);

    pintor.line_segment([r.left_top(), r.right_top()], claro); // topo
    pintor.line_segment([r.left_top(), r.left_bottom()], claro); // esquerda
    pintor.line_segment([r.left_bottom(), r.right_bottom()], escuro); //base
    pintor.line_segment([r.right_top(), r.right_bottom()], escuro); //direita  
}