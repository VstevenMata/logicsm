//! Colores de los dos temas, estilo de egui y botones dibujados a mano.

use super::*;

/// Colores de un tema. Hay dos: CLARO (pastel de index.html) y OSCURO.
/// Los de texto contrastan al menos 4,5:1 con `panel` y `codigo` (WCAG AA); `uno` y
/// `lavanda` son de cables y bordes, al menos 3:1.
pub(super) struct Paleta {
    pub(super) fondo: Color32,
    pub(super) panel: Color32,
    pub(super) tinta: Color32,
    pub(super) tenue: Color32,
    pub(super) linea: Color32,
    pub(super) suave: Color32,
    pub(super) lavanda: Color32,
    pub(super) lavanda_fondo: Color32,
    pub(super) salvia_fondo: Color32,
    pub(super) salvia_borde: Color32,
    pub(super) salvia_texto: Color32,
    pub(super) codigo: Color32,
    /// Puntos de la cuadrícula del lienzo (premultiplicado)
    pub(super) puntos: Color32,
    /// Cables y LEDs en 1 (en 0 usan `tenue`)
    pub(super) uno: Color32,
    /// Colores del código: estructura (`circuit`, `in`…), componentes (`and`, `split`…),
    /// números y textos, comentarios y lo que el lexer no entiende
    pub(super) clave: Color32,
    pub(super) componente: Color32,
    pub(super) numero: Color32,
    pub(super) comentario: Color32,
    pub(super) error: Color32,
}

pub(super) const CLARO: Paleta = Paleta {
    fondo: Color32::from_rgb(0xf8, 0xf8, 0xf5),
    panel: Color32::WHITE,
    tinta: Color32::from_rgb(0x29, 0x2b, 0x2a),
    tenue: Color32::from_rgb(0x66, 0x69, 0x64),
    linea: Color32::from_rgb(0xe5, 0xe6, 0xe1),
    suave: Color32::from_rgb(0xf2, 0xf3, 0xef),
    lavanda: Color32::from_rgb(0x8d, 0x74, 0xc2),
    lavanda_fondo: Color32::from_rgb(0xf0, 0xeb, 0xf8),
    salvia_fondo: Color32::from_rgb(0xe6, 0xee, 0xe7),
    salvia_borde: Color32::from_rgb(0xd7, 0xe4, 0xd9),
    salvia_texto: Color32::from_rgb(0x42, 0x63, 0x4a),
    codigo: Color32::from_rgb(0xfb, 0xfb, 0xf9),
    // rgba(67, 76, 69, 0.075)
    puntos: Color32::from_rgba_premultiplied(5, 6, 5, 19),
    uno: Color32::from_rgb(0x3a, 0x8f, 0x4c),
    // Colores de lirios: lila, rosa, lirio tigre (naranja) y tallo (verde)
    clave: Color32::from_rgb(0x76, 0x46, 0xb0),
    componente: Color32::from_rgb(0xab, 0x3c, 0x6c),
    numero: Color32::from_rgb(0x9e, 0x54, 0x10),
    comentario: Color32::from_rgb(0x5b, 0x76, 0x53),
    error: Color32::from_rgb(0xc4, 0x3d, 0x33),
};

// Gris verdoso (no negro puro) para que el pastel siga combinando
pub(super) const OSCURO: Paleta = Paleta {
    fondo: Color32::from_rgb(0x1d, 0x20, 0x1e),
    panel: Color32::from_rgb(0x25, 0x28, 0x26),
    tinta: Color32::from_rgb(0xe3, 0xe5, 0xe0),
    tenue: Color32::from_rgb(0xa3, 0xa8, 0xa1),
    linea: Color32::from_rgb(0x36, 0x3a, 0x37),
    suave: Color32::from_rgb(0x2e, 0x32, 0x2f),
    lavanda: Color32::from_rgb(0xb9, 0xa6, 0xe2),
    lavanda_fondo: Color32::from_rgb(0x3a, 0x34, 0x4d),
    salvia_fondo: Color32::from_rgb(0x2b, 0x3b, 0x2f),
    salvia_borde: Color32::from_rgb(0x3d, 0x55, 0x43),
    salvia_texto: Color32::from_rgb(0xa9, 0xd2, 0xb2),
    codigo: Color32::from_rgb(0x21, 0x24, 0x22),
    // rgba(255, 255, 255, 0.06)
    puntos: Color32::from_rgba_premultiplied(15, 15, 15, 15),
    uno: Color32::from_rgb(0x7c, 0xc9, 0x8b),
    clave: Color32::from_rgb(0xc9, 0xa8, 0xf0),
    componente: Color32::from_rgb(0xf0, 0xa0, 0xc4),
    numero: Color32::from_rgb(0xf2, 0xb4, 0x7a),
    comentario: Color32::from_rgb(0x9a, 0xb2, 0x94),
    error: Color32::from_rgb(0xf0, 0x7c, 0x70),
};

impl Paleta {
    /// Color de un valor: verde en 1, gris en 0, rojo en X y lavanda en Z
    pub(super) fn de(&self, v: Valor) -> Color32 {
        match v {
            Valor::Uno => self.uno,
            Valor::Cero => self.tenue,
            Valor::X => self.error,
            Valor::Z => self.lavanda,
        }
    }
}

/// La paleta del tema activo
pub(super) fn paleta(ui: &egui::Ui) -> &'static Paleta {
    match ui.ctx().theme() {
        Theme::Light => &CLARO,
        Theme::Dark => &OSCURO,
    }
}

/// Colores y bordes de los widgets de egui para los dos temas.
/// La primera vez arranca en claro; después, con el último que se eligió.
pub fn estilo(ctx: &egui::Context) {
    for (tema, c) in [(Theme::Light, &CLARO), (Theme::Dark, &OSCURO)] {
        ctx.style_mut_of(tema, |s| {
            let v = &mut s.visuals;
            v.panel_fill = c.panel;
            v.window_fill = c.panel;
            v.window_stroke = Stroke::new(1.0, c.linea);
            v.extreme_bg_color = c.codigo;
            v.override_text_color = Some(c.tinta);
            // Por defecto egui aclara la tinta a la mitad y queda bajo 4,5:1
            v.weak_text_color = Some(c.tenue);
            v.selection.bg_fill = c.lavanda_fondo;
            v.selection.stroke = Stroke::new(1.0, c.lavanda);
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.linea);
            for w in [
                &mut v.widgets.inactive,
                &mut v.widgets.hovered,
                &mut v.widgets.active,
            ] {
                w.corner_radius = CornerRadius::same(5);
                w.bg_stroke = Stroke::new(1.0, c.linea);
                w.expansion = 0.0;
            }
            v.widgets.hovered.bg_stroke = Stroke::new(1.0, c.lavanda);
            v.widgets.inactive.weak_bg_fill = c.panel;
            v.widgets.hovered.weak_bg_fill = c.suave;
            v.widgets.active.weak_bg_fill = c.suave;
            s.spacing.button_padding = vec2(9.0, 5.0);
        });
    }
}

/// Triángulo ▾ a la derecha de un botón que abre un menú. Se dibuja en vez de escribirlo:
/// en egui los símbolos dependen de las fuentes del sistema y en Linux salía un cuadro vacío.
pub(super) fn flecha_abajo(ui: &egui::Ui, boton: &egui::Response) {
    let c = boton.rect.right_center() - vec2(12.0, 0.0);
    let color = ui.visuals().widgets.style(boton).fg_stroke.color;
    ui.painter().add(Shape::convex_polygon(
        vec![
            c + vec2(-4.0, -2.0),
            c + vec2(4.0, -2.0),
            c + vec2(0.0, 3.0),
        ],
        color,
        egui::Stroke::NONE,
    ));
}

/// Línea ondulada de `x0` a `x1` a la altura `y`, como la de los correctores
pub(super) fn zigzag(p: &egui::Painter, x0: f32, x1: f32, y: f32, color: Color32) {
    let paso = 2.0;
    let puntos = (0..=((x1 - x0) / paso).ceil() as usize)
        .map(|i| {
            let x = (x0 + i as f32 * paso).min(x1);
            pos2(x, if i % 2 == 0 { y } else { y - 2.0 })
        })
        .collect();
    p.add(Shape::line(puntos, Stroke::new(1.0, color)));
}

/// Tamaño de la letra del editor de código
pub(super) const TAMANO_CODIGO: f32 = 15.0;
/// Distancia entre dos rayas anidadas
pub(super) const SEPARACION_RAYAS: f32 = 3.0;

/// Espacio sobre el texto de una línea con `n` rayas anidadas (igual abajo: egui lo reparte)
pub(super) fn margen_rayas(n: usize) -> f32 {
    2.0 + SEPARACION_RAYAS * n.saturating_sub(1) as f32
}

/// Una raya de negación sobre los bytes `rango`; nivel 1 es la más baja
#[derive(Clone)]
pub(super) struct Raya {
    pub(super) rango: std::ops::Range<usize>,
    pub(super) nivel: usize,
}

/// Rayas de `!A` y `!( ... )` fuera de la línea `crudo`, y los bytes que se esconden
/// (el `!` y los paréntesis del grupo). Solo con tokens: funciona aunque haya errores.
pub(super) fn rayas(
    codigo: &str,
    crudo: Option<&std::ops::Range<usize>>,
) -> (Vec<Raya>, Vec<usize>) {
    use logicsm_core::lexer::{Tipo as T, Token, tokenizar};
    let t = tokenizar(codigo).0;
    // Índice del token que cierra el que abre en `i`
    fn cierre(t: &[Token], i: usize) -> Option<usize> {
        let mut nivel = 0i32;
        for (k, x) in t.iter().enumerate().skip(i) {
            match x.tipo {
                T::ParAbre | T::CorAbre => nivel += 1,
                T::ParCierra | T::CorCierra => nivel -= 1,
                _ => {}
            }
            if nivel == 0 {
                return Some(k);
            }
        }
        None
    }
    // Último token de lo que niega un `!`: `A[3]`, `m.Q`, `buffer(A)`, `( ... )`, `!A`
    fn fin(t: &[Token], i: usize) -> Option<usize> {
        match t.get(i)?.tipo {
            T::Exclamacion => fin(t, i + 1),
            T::ParAbre => cierre(t, i),
            T::Entero(_) => Some(i),
            T::Ident(_) | T::Reservada(_) => {
                let mut j = i;
                loop {
                    match t.get(j + 1).map(|x| &x.tipo) {
                        Some(T::CorAbre | T::ParAbre) => j = cierre(t, j + 1)?,
                        Some(T::Punto)
                            if matches!(t.get(j + 2).map(|x| &x.tipo), Some(T::Ident(_))) =>
                        {
                            j += 2
                        }
                        _ => return Some(j),
                    }
                }
            }
            _ => None,
        }
    }
    // (todo lo escrito, lo que cubre la raya, bytes escondidos)
    let mut hechas: Vec<(std::ops::Range<usize>, std::ops::Range<usize>, Vec<usize>)> = Vec::new();
    for (k, x) in t.iter().enumerate() {
        if x.tipo != T::Exclamacion {
            continue;
        }
        let Some(f) = fin(&t, k + 1) else { continue };
        let todo = x.rango.start..t[f].rango.end;
        if crudo.is_some_and(|l| todo.start < l.end && todo.end > l.start) {
            continue;
        }
        if t[k + 1].tipo == T::ParAbre && f > k + 2 {
            let cubre = t[k + 2].rango.start..t[f - 1].rango.end;
            hechas.push((
                todo,
                cubre,
                vec![x.rango.start, t[k + 1].rango.start, t[f].rango.start],
            ));
        } else {
            hechas.push((
                todo,
                t[k + 1].rango.start..t[f].rango.end,
                vec![x.rango.start],
            ));
        }
    }
    // Nivel: uno más que la raya más alta que tiene adentro
    hechas.sort_by_key(|(todo, ..)| todo.len());
    let mut niveles: Vec<usize> = Vec::new();
    for (i, (todo, ..)) in hechas.iter().enumerate() {
        let adentro = (0..i)
            .filter(|&j| todo.start <= hechas[j].0.start && hechas[j].0.end <= todo.end)
            .map(|j| niveles[j])
            .max()
            .unwrap_or(0);
        niveles.push(adentro + 1);
    }
    let mut lista = Vec::new();
    let mut ocultos = Vec::new();
    for ((_, rango, escondidos), nivel) in hechas.into_iter().zip(niveles) {
        lista.push(Raya { rango, nivel });
        ocultos.extend(escondidos);
    }
    (lista, ocultos)
}

/// Pinta las rayas de negación sobre un texto ya dibujado (`galley` puesto en `origen`)
#[allow(clippy::too_many_arguments)]
pub(super) fn pintar_rayas(
    p: &egui::Painter,
    galley: &egui::Galley,
    origen: Vec2,
    texto: &str,
    rayas: &[Raya],
    alto_fuente: f32,
    digito: f32,
    color: Color32,
) {
    for raya in rayas {
        let (Some(dentro), Some(antes)) =
            (texto.get(raya.rango.clone()), texto.get(..raya.rango.start))
        else {
            continue;
        };
        let desde = antes.chars().count();
        // Un tramo por fila (una expresión larga se parte): (arriba, alto, desde x, hasta x)
        let mut tramos: Vec<(f32, f32, f32, f32)> = Vec::new();
        for k in 0..dentro.chars().count() {
            let r = galley.pos_from_cursor(egui::text::CCursor::new(desde + k));
            match tramos.last_mut() {
                Some((arriba, _, _, hasta)) if *arriba == r.top() => *hasta = r.left() + digito,
                _ => tramos.push((r.top(), r.height(), r.left(), r.left() + digito)),
            }
        }
        for (arriba, alto, x0, x1) in tramos {
            // Nivel 1 justo sobre las letras; cada nivel, más arriba
            let letras = arriba + (alto - alto_fuente) / 2.0;
            let y = letras + 1.0 - SEPARACION_RAYAS * (raya.nivel - 1) as f32;
            p.hline(
                (x0 + origen.x)..=(x1 + origen.x),
                y + origen.y,
                Stroke::new(1.6, color),
            );
        }
    }
}

/// Ver → Versión extendida: (byte donde empieza la sentencia, `≡ fórmula`) de cada
/// asignación con XOR, NAND, NOR o XNOR, armadas solo con AND, OR y NOT
pub(super) fn pistas(
    circuitos: &[logicsm_core::parser::Circuito],
    fuente: &str,
) -> Vec<(usize, String)> {
    use logicsm_core::parser::Sentencia;
    fn recorrer(sentencias: &[Sentencia], fuente: &str, lista: &mut Vec<(usize, String)>) {
        for s in sentencias {
            match s {
                Sentencia::Asignar(a, e) if desarma(e) => {
                    lista.push((
                        a.nombre.rango.start,
                        format!("≡ {}", extendida(e, fuente, 0)),
                    ));
                }
                Sentencia::For { cuerpo, .. } => recorrer(cuerpo, fuente, lista),
                _ => {}
            }
        }
    }
    let mut lista = Vec::new();
    for c in circuitos {
        recorrer(&c.sentencias, fuente, &mut lista);
    }
    lista
}

/// ¿Tiene algo que la versión extendida cambia?
fn desarma(e: &logicsm_core::parser::Expr) -> bool {
    use logicsm_core::parser::Expr;
    match e {
        Expr::Compuerta(c, p) => {
            matches!(c, Compuerta::Nand | Compuerta::Nor)
                || (matches!(c, Compuerta::Xor | Compuerta::Xnor) && p.len() == 2)
                || p.iter().any(desarma)
        }
        Expr::Instancia(_, p) => p.iter().any(desarma),
        _ => false,
    }
}

/// La fórmula con solo AND, OR y NOT. `contexto`: qué tan fuerte une lo de afuera
/// (1 `+`, 2 `^`, 3 `*`, 4 `!`); si une más que esto, va entre paréntesis.
/// ponytail: XOR y XNOR de 3 o más entradas quedan con `^` (desarmados crecen al doble por entrada)
fn extendida(e: &logicsm_core::parser::Expr, f: &str, contexto: u8) -> String {
    use Compuerta::*;
    use logicsm_core::parser::Expr;
    let unir = |partes: Vec<String>, operador: &str, fuerza: u8| {
        let texto = partes.join(operador);
        if fuerza < contexto {
            format!("({texto})")
        } else {
            texto
        }
    };
    let todas = |p: &[Expr], fuerza: u8| -> Vec<String> {
        p.iter().map(|x| extendida(x, f, fuerza)).collect()
    };
    let negar = |x: &Expr| format!("!{}", extendida(x, f, 4));
    match e {
        Expr::Senal(a) => {
            let fin = match &a.miembro {
                Some((n, i)) => i.as_ref().map_or(n.rango.end, |i| i.rango.end),
                None => a
                    .indice
                    .as_ref()
                    .map_or(a.nombre.rango.end, |i| i.rango.end),
            };
            f[a.nombre.rango.start..fin].to_string()
        }
        Expr::Constante(v) => u8::from(*v).to_string(),
        Expr::Split(_, _, r) | Expr::Molde(_, r) => f[r.clone()].to_string(),
        Expr::Instancia(n, p) => format!("{}({})", n.texto, todas(p, 0).join(", ")),
        Expr::Compuerta(c, p) => match c {
            And => unir(todas(p, 3), " * ", 3),
            Or => unir(todas(p, 1), " + ", 1),
            Not => negar(&p[0]),
            // De Morgan
            Nand => unir(p.iter().map(negar).collect(), " + ", 1),
            Nor => unir(p.iter().map(negar).collect(), " * ", 3),
            Xor if p.len() == 2 => {
                let (a, b) = (extendida(&p[0], f, 3), extendida(&p[1], f, 3));
                unir(
                    vec![
                        format!("{a} * {}", negar(&p[1])),
                        format!("{} * {b}", negar(&p[0])),
                    ],
                    " + ",
                    1,
                )
            }
            Xnor if p.len() == 2 => {
                let (a, b) = (extendida(&p[0], f, 3), extendida(&p[1], f, 3));
                unir(
                    vec![
                        format!("{a} * {b}"),
                        format!("{} * {}", negar(&p[0]), negar(&p[1])),
                    ],
                    " + ",
                    1,
                )
            }
            Xor => unir(todas(p, 2), " ^ ", 2),
            Xnor => format!("!({})", todas(p, 2).join(" ^ ")),
            Buffer => format!("buffer({})", extendida(&p[0], f, 0)),
            Tristate => format!("tristate({})", todas(p, 0).join(", ")),
        },
    }
}

/// El código con un color por tipo de token, para el editor. Fuera de la línea `crudo`
/// (la del cursor) se ve en álgebra: `*` → `•`, `^` → `⊕` (más grandes, igual que `+`) y
/// sin los `ocultos` (las rayas se pintan aparte). Cada cambio es de un carácter por otro,
/// así el cursor no se corre. Cada línea crece según cuántas rayas anidadas tiene.
pub(super) fn colorear(
    codigo: &str,
    fuente: &FontId,
    c: &Paleta,
    crudo: Option<&std::ops::Range<usize>>,
    rayas: &[Raya],
    ocultos: &[usize],
    alto_fuente: f32,
) -> egui::text::LayoutJob {
    use logicsm_core::lexer::{Reservada as R, Tipo as T, resaltar};
    let (tokens, errores) = resaltar(codigo);
    let mut tramos: Vec<(std::ops::Range<usize>, Color32)> = tokens
        .iter()
        .map(|t| {
            let color = match &t.tipo {
                T::Reservada(R::Circuit | R::Main | R::For | R::In | R::Out) => c.clave,
                T::Reservada(_) => c.componente,
                T::Entero(_) | T::Texto(_) => c.numero,
                T::Comentario => c.comentario,
                T::Ident(_) => c.tinta,
                T::Mas | T::Asterisco | T::Circunflejo | T::Exclamacion => c.componente,
                _ => c.tenue,
            };
            (t.rango.clone(), color)
        })
        .chain(errores.iter().map(|e| (e.rango.clone(), c.error)))
        .collect();
    // Estable: un comentario sin cerrar es token y error a la vez, y gana el token
    tramos.sort_by_key(|(r, _)| r.start);

    // Rayas anidadas de cada línea
    let inicios: Vec<usize> = std::iter::once(0)
        .chain(codigo.match_indices('\n').map(|(k, _)| k + 1))
        .collect();
    let linea_de = |byte: usize| inicios.partition_point(|&i| i <= byte) - 1;
    let mut niveles = vec![0; inicios.len()];
    for r in rayas {
        for n in &mut niveles[linea_de(r.rango.start)..=linea_de(r.rango.end.saturating_sub(1))] {
            *n = (*n).max(r.nivel);
        }
    }
    let grande = FontId::new(fuente.size * 1.2, fuente.family.clone());

    let mut trabajo = egui::text::LayoutJob::default();
    let mut agregar = |desde: usize, hasta: usize, mut color| {
        let mut texto = &codigo[desde..hasta];
        let mut letra = fuente;
        if !crudo.is_some_and(|l| l.start <= desde && desde < l.end) {
            (texto, letra) = match texto {
                "*" => ("•", &grande),
                "^" => ("⊕", &grande),
                "+" => ("+", &grande),
                otro => (otro, fuente),
            };
            if ocultos.contains(&desde) {
                color = Color32::TRANSPARENT;
            }
        }
        // Por línea: los espacios entre tokens pueden cruzar un salto de línea
        let mut k = desde;
        for pedazo in texto.split_inclusive('\n') {
            let mut formato = egui::TextFormat::simple(letra.clone(), color);
            let margen = margen_rayas(niveles[linea_de(k)]);
            formato.line_height = Some(alto_fuente + 2.0 * margen);
            trabajo.append(pedazo, 0.0, formato);
            k += pedazo.len();
        }
    };
    let mut fin = 0;
    for (r, color) in tramos {
        if r.start < fin {
            continue;
        }
        // Espacios y saltos de línea entre tokens
        agregar(fin, r.start, c.tinta);
        agregar(r.start, r.end, color);
        fin = r.end;
    }
    agregar(fin, codigo.len(), c.tinta);
    trabajo
}

/// Título de sección ("Proyecto", "Entradas"…)
pub(super) fn titulo(ui: &mut egui::Ui, texto: &str) {
    ui.label(RichText::new(texto).size(12.0).strong());
    ui.add_space(8.0);
}

/// Texto tenue para secciones vacías
pub(super) fn vacio(ui: &mut egui::Ui, texto: &str) {
    ui.label(RichText::new(texto).size(11.5).color(paleta(ui).tenue));
}

/// En el celular los botones miden 40 de alto; en menús y listas desplegables
/// quedan más bajos para que la lista quepa junto a su botón (en escritorio no cambia nada)
pub(super) fn filas_chicas(ui: &mut egui::Ui) {
    let alto = &mut ui.spacing_mut().interact_size.y;
    *alto = alto.min(30.0);
}

/// Encabezado de 38 px con línea inferior, para el editor y el lienzo
/// Devuelve el lugar libre de la cabecera a la derecha del título (para poner controles)
pub(super) fn cabecera(ui: &mut egui::Ui, texto: &str) -> Rect {
    let c = paleta(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 0.0, c.panel);
    p.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, c.linea),
    );
    let titulo = p.text(
        pos2(rect.left() + 13.0, rect.center().y),
        Align2::LEFT_CENTER,
        texto,
        FontId::proportional(12.0),
        c.tinta,
    );
    Rect::from_min_max(pos2(titulo.right() + 14.0, rect.top()), rect.right_bottom())
}

pub(super) enum Lado {
    Izquierda,
    Abajo,
    Derecha,
}

/// Muestra u oculta un panel. Dibuja la ventana con ese panel marcado, como en VS Code:
/// relleno si se ve, solo el borde si está oculto.
pub(super) fn boton_panel(ui: &mut egui::Ui, visible: bool, lado: Lado, ayuda: &str) -> bool {
    let c = paleta(ui);
    let (rect, r) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let p = ui.painter();
    if r.hovered() {
        p.rect_filled(rect, 5.0, c.suave);
    }
    let color = if visible { c.tinta } else { c.tenue };
    let trazo = Stroke::new(1.2, color);
    let marco = Rect::from_center_size(rect.center(), vec2(16.0, 12.0));
    let parte = match lado {
        Lado::Izquierda => Rect::from_min_max(marco.min, pos2(marco.left() + 5.0, marco.bottom())),
        Lado::Abajo => Rect::from_min_max(pos2(marco.left(), marco.bottom() - 4.0), marco.max),
        Lado::Derecha => Rect::from_min_max(pos2(marco.right() - 5.0, marco.top()), marco.max),
    };
    if visible {
        p.rect_filled(parte, 0.0, color);
    } else {
        p.rect_stroke(parte, 0.0, trazo, StrokeKind::Inside);
    }
    p.rect_stroke(marco, 2.0, trazo, StrokeKind::Inside);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(ayuda)
        .clicked()
}

#[derive(Clone, Copy)]
pub(super) enum Icono {
    Ejecutar,
    Pausa,
    Paso,
    Reiniciar,
    Luna,
    Sol,
}

/// Botón plano con un ícono dibujado a la izquierda del texto
pub(super) fn boton(
    ui: &mut egui::Ui,
    texto: &str,
    icono: Icono,
    principal: bool,
) -> egui::Response {
    let c = paleta(ui);
    let (fondo, borde, color) = if principal {
        (c.salvia_fondo, c.salvia_borde, c.salvia_texto)
    } else {
        (c.panel, c.linea, c.tinta)
    };
    // Los espacios dejan lugar para el ícono
    let r = ui.add(
        egui::Button::new(
            RichText::new(format!("     {texto}"))
                .size(12.5)
                .color(color),
        )
        .fill(fondo)
        .stroke(Stroke::new(1.0, borde))
        .min_size(vec2(0.0, 28.0)),
    );
    let centro = pos2(r.rect.left() + 15.0, r.rect.center().y);
    let p = ui.painter();
    let trazo = Stroke::new(1.5, color);
    match icono {
        Icono::Ejecutar => {
            let triangulo = vec![
                centro + vec2(-4.0, -5.0),
                centro + vec2(5.0, 0.0),
                centro + vec2(-4.0, 5.0),
            ];
            p.add(Shape::convex_polygon(triangulo, color, Stroke::NONE));
        }
        Icono::Pausa => {
            for x in [-3.0, 3.0] {
                let barra = Rect::from_center_size(centro + vec2(x, 0.0), vec2(3.0, 10.0));
                p.rect_filled(barra, 1.0, color);
            }
        }
        Icono::Paso => {
            let triangulo = vec![
                centro + vec2(-5.0, -5.0),
                centro + vec2(2.0, 0.0),
                centro + vec2(-5.0, 5.0),
            ];
            p.add(Shape::convex_polygon(triangulo, color, Stroke::NONE));
            p.line_segment([centro + vec2(5.0, -5.0), centro + vec2(5.0, 5.0)], trazo);
        }
        Icono::Reiniciar => {
            // ↻: arco de 290° abierto abajo que termina en una punta rellena
            let radio = 5.0;
            let punto = |g: f32| {
                let a = g.to_radians();
                centro + radio * vec2(-a.cos(), a.sin())
            };
            let arco: Vec<Pos2> = (0..=24)
                .map(|i| punto(40.0 - 290.0 * i as f32 / 24.0))
                .collect();
            let fin = arco[arco.len() - 1];
            let a = (40.0_f32 - 290.0).to_radians();
            // Tangente en el sentido del recorrido y dirección hacia afuera del círculo
            let tangente = vec2(-a.sin(), -a.cos());
            let afuera = vec2(-a.cos(), a.sin());
            p.add(Shape::line(arco, trazo));
            p.add(Shape::convex_polygon(
                vec![fin + afuera * 3.0, fin + tangente * 3.5, fin - afuera * 3.0],
                color,
                Stroke::NONE,
            ));
        }
        Icono::Luna => {
            // Círculo tapado por otro del color del fondo
            p.circle_filled(centro, 5.5, color);
            p.circle_filled(centro + vec2(2.8, -2.2), 4.6, fondo);
        }
        Icono::Sol => {
            p.circle_filled(centro, 2.8, color);
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                let d = vec2(a.cos(), a.sin());
                p.line_segment([centro + d * 4.6, centro + d * 6.4], trazo);
            }
        }
    }
    r
}
