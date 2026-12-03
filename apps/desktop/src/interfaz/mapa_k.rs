//! Pestaña Mapa K: el mapa de Karnaugh de la fórmula de la línea del cursor, con sus
//! grupos de colores y la fórmula mínima. Hasta 5 variables (con 5, dos mapas de 4).

use super::*;
use logicsm_core::parser::{Sentencia, parsear};
use logicsm_core::solucion::{expresion, salidas, variables};

/// Más variables ya no se dibujan: con 6 serían cuatro mapas y no se lee
const MAX_VARIABLES: usize = 5;
/// Lado de una celda: se toca cómodo con el dedo
const CELDA: f32 = 44.0;
/// Espacio para los rótulos de las filas (izquierda) y las columnas (arriba)
const ROTULO_FILAS: f32 = 48.0;
const ROTULO_COLUMNAS: f32 = 40.0;

/// Colores de los grupos, en orden fijo (nunca se repiten antes de 8 grupos). Paleta
/// categórica validada para daltonismo contra el fondo de cada tema; en el claro cuatro
/// quedan bajo 3:1, así que cada grupo también lleva su término escrito.
const GRUPOS_CLARO: [Color32; 8] = [
    Color32::from_rgb(0x25, 0x7d, 0xe0),
    Color32::from_rgb(0xf4, 0x72, 0x30),
    Color32::from_rgb(0x00, 0xb8, 0x94),
    Color32::from_rgb(0xf2, 0xa6, 0x00),
    Color32::from_rgb(0xee, 0x7f, 0xac),
    Color32::from_rgb(0x00, 0x8a, 0x17),
    Color32::from_rgb(0x6a, 0x4c, 0xe2),
    Color32::from_rgb(0xec, 0x46, 0x47),
];
const GRUPOS_OSCURO: [Color32; 8] = [
    Color32::from_rgb(0x33, 0x8c, 0xed),
    Color32::from_rgb(0xe7, 0x66, 0x24),
    Color32::from_rgb(0x00, 0xa8, 0x88),
    Color32::from_rgb(0xd2, 0x8e, 0x05),
    Color32::from_rgb(0xe2, 0x4d, 0x8b),
    Color32::from_rgb(0x0a, 0xac, 0x23),
    Color32::from_rgb(0x98, 0x87, 0xef),
    Color32::from_rgb(0xeb, 0x62, 0x63),
];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Celda {
    Cero,
    Uno,
    /// No importa (X): el grupo puede tomarla o no
    Libre,
}

pub(super) struct MapaK {
    /// La señal que recibe la fórmula (`Y`)
    destino: String,
    vars: Vec<String>,
    celdas: Vec<Celda>,
    /// Lo que da la fórmula escrita, para saber si se editó
    original: Vec<Celda>,
    grupos: Vec<Producto>,
    /// Grupo elegido en la línea de la mínima: los demás se ven tenues
    elegido: Option<usize>,
}

impl MapaK {
    fn armar(linea: &str) -> Result<MapaK, String> {
        let no_es = || {
            "Esa línea no es una fórmula de una señal. Toca una como Y = A * !B + C;".to_string()
        };
        // Sola dentro de un circuito: así no importa si el resto del archivo tiene errores
        let circuitos = parsear(&format!("circuit K {{\n{linea}\n}}")).map_err(|_| no_es())?;
        let Some(Sentencia::Asignar(_, e)) = circuitos.first().and_then(|c| c.sentencias.first())
        else {
            return Err(no_es());
        };
        let destino = linea.split('=').next().unwrap_or("").trim().to_string();
        let vars = variables(e).ok_or_else(|| {
            format!(
                "{destino} no es una fórmula de bits: tiene un circuito, un split, una memoria, \
                 un tristate o un rango."
            )
        })?;
        if vars.is_empty() {
            return Err(format!("{destino} no usa señales: siempre vale lo mismo."));
        }
        if vars.len() > MAX_VARIABLES {
            return Err(format!(
                "{destino} usa {} variables y el mapa K llega hasta {MAX_VARIABLES}. Para más, \
                 usa la Tabla de verdad.",
                vars.len()
            ));
        }
        let celdas: Vec<Celda> = salidas(e, &vars)
            .into_iter()
            .map(|b| if b { Celda::Uno } else { Celda::Cero })
            .collect();
        let mut mapa = MapaK {
            destino,
            vars,
            original: celdas.clone(),
            celdas,
            grupos: Vec::new(),
            elegido: None,
        };
        mapa.agrupar();
        Ok(mapa)
    }

    /// Los grupos son los productos de la suma mínima
    fn agrupar(&mut self) {
        let filas = |c: Celda| {
            (0..self.celdas.len())
                .filter(|&f| self.celdas[f] == c)
                .collect::<Vec<_>>()
        };
        self.grupos = minimizar(self.vars.len(), &filas(Celda::Uno), &filas(Celda::Libre));
        self.elegido = None;
    }

    fn minima(&self) -> String {
        expresion(&self.vars, &self.grupos)
    }

    fn termino(&self, g: usize) -> String {
        expresion(&self.vars, std::slice::from_ref(&self.grupos[g]))
    }
}

/// ¿El producto `p` cubre la fila `f`? (la primera variable es el bit más alto)
fn cubre(p: &Producto, f: usize) -> bool {
    let n = p.len();
    p.iter()
        .enumerate()
        .all(|(i, v)| v.is_none_or(|b| (f >> (n - 1 - i) & 1 == 1) == b))
}

/// Posición `k` en código Gray: 00, 01, 11, 10
fn gray(k: usize) -> usize {
    k ^ (k >> 1)
}

/// `5` con 3 bits → `101`
fn binario(v: usize, bits: usize) -> String {
    (0..bits)
        .rev()
        .map(|b| if v >> b & 1 == 1 { '1' } else { '0' })
        .collect()
}

/// Tramos seguidos de `marcadas` contando la vuelta (el borde de un mapa K toca el otro
/// borde): (inicio, largo, sale por la izquierda, sale por la derecha)
fn tramos(marcadas: &[bool]) -> Vec<(usize, usize, bool, bool)> {
    let n = marcadas.len();
    if marcadas.iter().all(|&m| m) {
        return vec![(0, n, false, false)];
    }
    let mut v = Vec::new();
    let mut k = 0;
    while k < n {
        if !marcadas[k] {
            k += 1;
            continue;
        }
        let inicio = k;
        while k < n && marcadas[k] {
            k += 1;
        }
        v.push((inicio, k - inicio, false, false));
    }
    // Un tramo pegado a cada borde es un solo grupo que da la vuelta
    if v.len() > 1 && marcadas[0] && marcadas[n - 1] {
        v[0].2 = true;
        let ultimo = v.len() - 1;
        v[ultimo].3 = true;
    }
    v
}

impl Interfaz {
    pub(super) fn pestana_mapa_k(&mut self, ui: &mut egui::Ui) {
        let c = paleta(ui);
        let actual = self.proyecto.actual();
        let linea = self
            .linea_k
            .as_ref()
            .filter(|(archivo, _)| *archivo == actual.nombre)
            .and_then(|&(_, l)| actual.codigo.lines().nth(l - 1).map(|t| (l, t.to_string())));
        let Some((numero, texto)) = linea else {
            vacio(
                ui,
                "Toca una línea del código con una fórmula, como Y = A * !B + C;, y su mapa K \
                 aparece aquí (hasta 5 variables).",
            );
            return;
        };
        // Se arma de nuevo solo si cambió el texto de la línea
        let clave = {
            use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
            BuildHasherDefault::<DefaultHasher>::default().hash_one(&texto)
        };
        if self.mapa_k.as_ref().is_none_or(|m| m.0 != clave) {
            self.mapa_k = Some((clave, MapaK::armar(&texto)));
        }
        let Some((_, armado)) = &mut self.mapa_k else {
            return;
        };
        let mapa = match armado {
            Ok(m) => m,
            Err(e) => {
                ui.label(RichText::new(format!("Línea {numero}")).color(c.tenue));
                vacio(ui, e);
                return;
            }
        };
        let colores = if ui.ctx().theme() == Theme::Dark {
            &GRUPOS_OSCURO
        } else {
            &GRUPOS_CLARO
        };
        let color = |g: usize| colores[g % colores.len()];

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Mapa K de {}", mapa.destino))
                    .size(14.0)
                    .strong(),
            );
            ui.label(RichText::new(format!("— línea {numero}")).color(c.tenue));
        });
        ui.label(
            RichText::new("Toca una celda para cambiarla: 0, 1 o X (no importa).")
                .size(11.0)
                .color(c.tenue),
        );
        ui.add_space(8.0);

        // La fórmula mínima: cada término es una pastilla con el color de su grupo.
        // Tocarla resalta ese grupo en el mapa; pasar el mouse también.
        let mut encima = None;
        let mut elegir = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            ui.label(
                RichText::new(format!("{} =", mapa.destino))
                    .monospace()
                    .size(13.0),
            );
            if mapa.grupos.is_empty() {
                ui.label(RichText::new("0").monospace().size(13.0));
            }
            for g in 0..mapa.grupos.len() {
                if g > 0 {
                    ui.label(RichText::new("+").monospace().size(13.0));
                }
                let r = pastilla(ui, c, &mapa.termino(g), color(g), mapa.elegido == Some(g));
                if r.hovered() {
                    encima = Some(g);
                }
                if r.clicked() {
                    elegir = Some(g);
                }
            }
        });
        if let Some(g) = elegir {
            mapa.elegido = (mapa.elegido != Some(g)).then_some(g);
        }
        let resaltado = encima.or(mapa.elegido);
        ui.add_space(10.0);

        // Los mapas: con 5 variables, uno por cada valor de la primera
        let n = mapa.vars.len();
        let mapas = if n == MAX_VARIABLES { 2 } else { 1 };
        let resto = n - usize::from(mapas == 2);
        let bits_filas = resto / 2;
        let bits_columnas = resto - bits_filas;
        let (filas, columnas) = (1usize << bits_filas, 1usize << bits_columnas);
        let titulo = if mapas == 2 { 20.0 } else { 0.0 };
        let un_mapa = vec2(
            ROTULO_FILAS + columnas as f32 * CELDA,
            titulo + ROTULO_COLUMNAS + filas as f32 * CELDA,
        );
        let separacion = 28.0;
        let lado_a_lado = mapas == 1 || ui.available_width() >= 2.0 * un_mapa.x + separacion;
        let total = if lado_a_lado {
            vec2(
                mapas as f32 * un_mapa.x + (mapas - 1) as f32 * separacion,
                un_mapa.y,
            )
        } else {
            vec2(un_mapa.x, 2.0 * un_mapa.y + separacion)
        };
        let (zona, _) = ui.allocate_exact_size(total + vec2(8.0, 8.0), Sense::hover());
        let p = ui.painter();
        let vars_filas = mapa.vars[mapas - 1..mapas - 1 + bits_filas].join("");
        let vars_columnas = mapa.vars[mapas - 1 + bits_filas..].join("");
        let mut cambiar = None;
        for m in 0..mapas {
            let origen = zona.min
                + vec2(4.0, 4.0)
                + if lado_a_lado {
                    vec2(m as f32 * (un_mapa.x + separacion), 0.0)
                } else {
                    vec2(0.0, m as f32 * (un_mapa.y + separacion))
                };
            if mapas == 2 {
                p.text(
                    origen + vec2(ROTULO_FILAS, 0.0),
                    Align2::LEFT_TOP,
                    format!("{} = {m}", mapa.vars[0]),
                    FontId::proportional(13.0),
                    c.tinta,
                );
            }
            let arriba_izq = origen + vec2(0.0, titulo);
            let celdas = Rect::from_min_size(
                arriba_izq + vec2(ROTULO_FILAS, ROTULO_COLUMNAS),
                vec2(columnas as f32 * CELDA, filas as f32 * CELDA),
            );
            // Esquina: las variables de las filas abajo y las de las columnas arriba
            let esquina = Rect::from_min_max(arriba_izq, celdas.min);
            p.line_segment(
                [esquina.min + vec2(6.0, 6.0), esquina.max - vec2(2.0, 2.0)],
                Stroke::new(1.0, c.tenue),
            );
            let rotulo = FontId::monospace(12.0);
            p.text(
                esquina.left_bottom() + vec2(4.0, -4.0),
                Align2::LEFT_BOTTOM,
                &vars_filas,
                rotulo.clone(),
                c.tinta,
            );
            p.text(
                esquina.right_top() + vec2(-2.0, 4.0),
                Align2::RIGHT_TOP,
                &vars_columnas,
                rotulo.clone(),
                c.tinta,
            );
            for k in 0..columnas {
                p.text(
                    pos2(celdas.left() + (k as f32 + 0.5) * CELDA, celdas.top() - 6.0),
                    Align2::CENTER_BOTTOM,
                    binario(gray(k), bits_columnas),
                    FontId::monospace(11.0),
                    c.tenue,
                );
            }
            for k in 0..filas {
                p.text(
                    pos2(celdas.left() - 8.0, celdas.top() + (k as f32 + 0.5) * CELDA),
                    Align2::RIGHT_CENTER,
                    binario(gray(k), bits_filas),
                    FontId::monospace(11.0),
                    c.tenue,
                );
            }
            // Fila de la tabla de verdad que va en la celda (fila k, columna j)
            let fila_de = |k: usize, j: usize| (m << resto) | (gray(k) << bits_columnas) | gray(j);
            for k in 0..filas {
                for j in 0..columnas {
                    let f = fila_de(k, j);
                    let r = Rect::from_min_size(
                        celdas.min + vec2(j as f32 * CELDA, k as f32 * CELDA),
                        Vec2::splat(CELDA),
                    );
                    let resp = ui.interact(r, ui.scope_id().with(("celda_k", f)), Sense::click());
                    let fondo = if resp.hovered() { c.suave } else { c.panel };
                    p.rect(r, 0.0, fondo, Stroke::new(1.0, c.linea), StrokeKind::Inside);
                    let (t, tinta) = match mapa.celdas[f] {
                        Celda::Uno => ("1", c.tinta),
                        Celda::Cero => ("0", c.tenue),
                        Celda::Libre => ("X", c.clave),
                    };
                    p.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        t,
                        FontId::monospace(16.0),
                        tinta,
                    );
                    // El número de fila (minterm), chiquito en la esquina
                    p.text(
                        r.left_top() + vec2(4.0, 3.0),
                        Align2::LEFT_TOP,
                        f.to_string(),
                        FontId::monospace(9.0),
                        c.tenue,
                    );
                    if resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        cambiar = Some(f);
                    }
                }
            }
            p.rect_stroke(celdas, 2.0, Stroke::new(1.5, c.tinta), StrokeKind::Outside);

            // Los grupos: un rectángulo redondeado por tramo; el que da la vuelta sale por
            // el borde (se recorta un poco afuera del mapa)
            let recorte = p.with_clip_rect(celdas.expand(5.0));
            for (g, prod) in mapa.grupos.iter().enumerate() {
                let filas_g: Vec<bool> = (0..filas)
                    .map(|k| (0..columnas).any(|j| cubre(prod, fila_de(k, j))))
                    .collect();
                let columnas_g: Vec<bool> = (0..columnas)
                    .map(|j| (0..filas).any(|k| cubre(prod, fila_de(k, j))))
                    .collect();
                let tenue = resaltado.is_some_and(|e| e != g);
                let base = color(g);
                let (trazo, relleno) = if tenue {
                    (base.gamma_multiply(0.25), Color32::TRANSPARENT)
                } else if resaltado == Some(g) {
                    (base, base.gamma_multiply(0.22))
                } else {
                    (base, base.gamma_multiply(0.10))
                };
                let ancho = if resaltado == Some(g) { 3.5 } else { 2.5 };
                // Cada grupo un poco más adentro que el anterior: si se tapan, se ven todos
                let adentro = 4.0 + (g % 4) as f32 * 3.0;
                for &(fk, nk, arriba, abajo) in &tramos(&filas_g) {
                    for &(fj, nj, izquierda, derecha) in &tramos(&columnas_g) {
                        let mut r = Rect::from_min_size(
                            celdas.min + vec2(fj as f32 * CELDA, fk as f32 * CELDA),
                            vec2(nj as f32 * CELDA, nk as f32 * CELDA),
                        )
                        .shrink(adentro);
                        if izquierda {
                            r.min.x = celdas.left() - 12.0;
                        }
                        if derecha {
                            r.max.x = celdas.right() + 12.0;
                        }
                        if arriba {
                            r.min.y = celdas.top() - 12.0;
                        }
                        if abajo {
                            r.max.y = celdas.bottom() + 12.0;
                        }
                        recorte.rect(
                            r,
                            10.0,
                            relleno,
                            Stroke::new(ancho, trazo),
                            StrokeKind::Middle,
                        );
                    }
                }
            }
        }
        if let Some(f) = cambiar {
            mapa.celdas[f] = match mapa.celdas[f] {
                Celda::Cero => Celda::Uno,
                Celda::Uno => Celda::Libre,
                Celda::Libre => Celda::Cero,
            };
            mapa.agrupar();
        }

        ui.add_space(10.0);
        let editado = mapa.celdas != mapa.original;
        let minima = format!("{} = {};", mapa.destino, mapa.minima());
        let mut escribir_minima = false;
        ui.horizontal_wrapped(|ui| {
            filas_chicas(ui);
            escribir_minima = ui
                .button("Escribir la mínima en el código")
                .on_hover_text(format!("Cambia la línea {numero} por {minima}"))
                .clicked();
            if editado
                && ui
                    .button("Restaurar")
                    .on_hover_text("Vuelve a la fórmula escrita")
                    .clicked()
            {
                mapa.celdas = mapa.original.clone();
                mapa.agrupar();
            }
        });
        if escribir_minima {
            self.reemplazar_linea(numero, &minima);
        }
    }

    /// Cambia la línea `numero` del archivo abierto por `nueva`, con la misma sangría y lo
    /// que había después del `;` (un comentario, por ejemplo)
    fn reemplazar_linea(&mut self, numero: usize, nueva: &str) {
        let codigo = &mut self.proyecto.actual_mut().codigo;
        let inicio: usize = codigo
            .split_inclusive('\n')
            .take(numero - 1)
            .map(str::len)
            .sum();
        let fin = codigo[inicio..]
            .find('\n')
            .map_or(codigo.len(), |k| inicio + k);
        let vieja = &codigo[inicio..fin];
        let sangria = &vieja[..vieja.len() - vieja.trim_start().len()];
        let despues = vieja.split_once(';').map_or("", |(_, d)| d);
        let linea = format!("{sangria}{nueva}{despues}");
        codigo.replace_range(inicio..fin, &linea);
        self.compilar_en = Some(0.0);
    }
}

/// Un término de la fórmula mínima: borde y punto del color de su grupo, texto en tinta
fn pastilla(
    ui: &mut egui::Ui,
    c: &Paleta,
    texto: &str,
    color: Color32,
    elegida: bool,
) -> egui::Response {
    let fuente = FontId::monospace(13.0);
    let g = ui
        .painter()
        .layout_no_wrap(texto.to_string(), fuente, c.tinta);
    let alto = if ui.ctx().content_rect().width() < ANCHO_MOVIL {
        36.0
    } else {
        28.0
    };
    let tam = vec2(g.size().x + 34.0, alto);
    let (r, resp) = ui.allocate_exact_size(tam, Sense::click());
    let p = ui.painter();
    let relleno = if elegida {
        color.gamma_multiply(0.22)
    } else if resp.hovered() {
        c.suave
    } else {
        c.panel
    };
    p.rect(
        r,
        r.height() / 2.0,
        relleno,
        Stroke::new(if elegida { 2.5 } else { 1.5 }, color),
        StrokeKind::Inside,
    );
    p.circle_filled(r.left_center() + vec2(14.0, 0.0), 5.0, color);
    p.galley(
        pos2(r.left() + 24.0, r.center().y - g.size().y / 2.0),
        g,
        c.tinta,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Resalta este grupo en el mapa")
}
