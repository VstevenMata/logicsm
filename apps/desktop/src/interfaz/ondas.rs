//! Pestaña Ondas: lo que miran las sondas (`probe`), como en un analizador lógico.

use super::*;

/// Muestras que se guardan. La caja de la sonda en el lienzo dibuja las últimas `MUESTRAS`.
const HISTORIA: usize = 600;
/// Ancho de una muestra en la pestaña: el de siempre y los límites del zoom
const ANCHO_MUESTRA: f32 = 10.0;
const ZOOM: std::ops::RangeInclusive<f32> = 2.0..=48.0;

/// Historia de las sondas del principal: solo lo que miran, no toda la red
#[derive(Default)]
pub(super) struct Ondas {
    /// Cada onda con su nombre (`q0`, `Q[2]`) y el nodo que mira, en el orden de las sondas
    pub(super) senales: Vec<(String, usize)>,
    pub(super) muestras: VecDeque<Muestra>,
    /// Medios ciclos del reloj desde Reiniciar o desde que se compiló
    medios: u64,
    /// Muestras tomadas en total: numera cada una aunque las viejas se descarten
    total: u64,
}

pub(super) struct Muestra {
    /// En qué medio ciclo se tomó (para medir frecuencias)
    medio: u64,
    /// Valor del reloj del sistema: dónde están los flancos de subida
    reloj: bool,
    /// Un valor por cada una de `senales`
    pub(super) valores: Vec<Valor>,
}

impl Ondas {
    /// Posición en `senales` de la onda que mira el nodo `nodo`
    pub(super) fn indice(&self, nodo: usize) -> Option<usize> {
        self.senales.iter().position(|s| s.1 == nodo)
    }

    /// Número de la primera muestra guardada
    fn primera(&self) -> u64 {
        self.total - self.muestras.len() as u64
    }

    /// Frecuencia de la onda `k`, contando sus flancos de subida: el período en medios
    /// ciclos del reloj, pasado a Hz con la frecuencia del sistema.
    fn frecuencia(&self, k: usize, hz: f64) -> Option<f64> {
        let mut subidas = self
            .muestras
            .iter()
            .zip(self.muestras.iter().skip(1))
            .filter(|(a, b)| a.valores[k] != Valor::Uno && b.valores[k] == Valor::Uno)
            .map(|(_, b)| b.medio);
        let primera = subidas.next()?;
        let (cuantas, ultima) = subidas.fold((0u64, primera), |(n, _), m| (n + 1, m));
        let periodo = (ultima - primera) as f64 / cuantas.max(1) as f64;
        (cuantas > 0 && periodo > 0.0).then_some(2.0 * hz / periodo)
    }
}

/// Guarda una muestra en cada medio ciclo del reloj (`tic`) o cuando cambia algo que
/// miran las sondas
pub(super) fn muestrear(
    red: &Netlist,
    valores: &[Valor],
    ondas: &mut Ondas,
    tic: bool,
    reloj: bool,
) {
    if ondas.senales.is_empty() {
        ondas.senales = red
            .instancias
            .iter()
            .filter(|i| i.circuito == "probe")
            .flat_map(|i| i.entradas.iter().cloned())
            .collect();
        if ondas.senales.is_empty() {
            return;
        }
    }
    ondas.medios += u64::from(tic);
    let ahora: Vec<Valor> = ondas
        .senales
        .iter()
        .map(|s| valores.get(s.1).copied().unwrap_or_default())
        .collect();
    let cambio = ondas.muestras.back().is_none_or(|m| m.valores != ahora);
    if tic || cambio {
        if ondas.muestras.len() == HISTORIA {
            ondas.muestras.pop_front();
        }
        ondas.muestras.push_back(Muestra {
            medio: ondas.medios,
            reloj,
            valores: ahora,
        });
        ondas.total += 1;
    }
}

/// Lo que se elige en la pestaña Ondas
pub(super) struct VistaOndas {
    /// Puntos por muestra (el zoom)
    ancho: f32,
    /// Buses que se ven bit a bit
    abiertos: HashSet<String>,
    /// Muestra marcada con un click o un toque (su número, ver `Ondas::total`)
    regla: Option<u64>,
}

impl Default for VistaOndas {
    fn default() -> Self {
        Self {
            ancho: ANCHO_MUESTRA,
            abiertos: HashSet::new(),
            regla: None,
        }
    }
}

/// Una fila: un bit, o un bus (`Q[0]`, `Q[1]`... seguidos) con el peso de cada bit
enum Fila {
    Bit {
        k: usize,
        sangria: bool,
    },
    Bus {
        base: String,
        bits: Vec<(u32, usize)>,
    },
}

/// `Q[2]` → (`Q`, 2)
fn bit_de(nombre: &str) -> Option<(&str, u32)> {
    let (base, resto) = nombre.split_once('[')?;
    Some((base, resto.strip_suffix(']')?.parse().ok()?))
}

fn filas(senales: &[(String, usize)], abiertos: &HashSet<String>) -> Vec<Fila> {
    let mut filas = Vec::new();
    let mut k = 0;
    while k < senales.len() {
        let grupo = bit_de(&senales[k].0).map(|(base, _)| base);
        let fin = (k..senales.len())
            .take_while(|&j| grupo.is_some() && bit_de(&senales[j].0).map(|b| b.0) == grupo)
            .last()
            .map_or(k + 1, |j| j + 1);
        match grupo {
            Some(base) if fin - k > 1 => {
                let bits = (k..fin)
                    .filter_map(|j| bit_de(&senales[j].0).map(|(_, peso)| (peso, j)))
                    .collect();
                let abierto = abiertos.contains(base);
                filas.push(Fila::Bus {
                    base: base.to_string(),
                    bits,
                });
                if abierto {
                    filas.extend((k..fin).map(|k| Fila::Bit { k, sangria: true }));
                }
            }
            _ => filas.push(Fila::Bit { k, sangria: false }),
        }
        k = fin;
    }
    filas
}

/// Valor de un bus en una muestra; `None` si algún bit es X o Z
fn valor_bus(bits: &[(u32, usize)], m: &Muestra) -> Option<u64> {
    bits.iter()
        .try_fold(0u64, |total, &(peso, k)| match m.valores[k] {
            Valor::Uno => Some(total | 1u64.checked_shl(peso).unwrap_or(0)),
            Valor::Cero => Some(total),
            _ => None,
        })
}

/// `12.5` → `12,5 Hz`; `3.0` → `3 Hz`
fn en_hz(hz: f64) -> String {
    let t = if hz >= 10.0 {
        format!("{hz:.0}")
    } else {
        format!("{hz:.1}")
    };
    format!("{} Hz", t.trim_end_matches(".0").replace('.', ","))
}

impl Interfaz {
    pub(super) fn pestana_ondas(&mut self, ui: &mut egui::Ui) {
        let c = paleta(ui);
        if self.ondas.senales.is_empty() {
            vacio(
                ui,
                "Agrega una sonda al circuito, como probe P(CLK, Q);, y sus ondas aparecen aquí.",
            );
            return;
        }
        if self.ondas.muestras.is_empty() {
            vacio(ui, "Ejecuta (F5) o cambia una entrada para ver las ondas.");
            return;
        }
        let filas = filas(&self.ondas.senales, &self.vista_ondas.abiertos);
        let v = &mut self.vista_ondas;
        let ondas = &self.ondas;
        let n = ondas.muestras.len();
        let primera = ondas.primera();

        // Barra: cuántas muestras, zoom y la regla
        ui.horizontal_wrapped(|ui| {
            filas_chicas(ui);
            ui.label(RichText::new(format!("{n} muestras")).color(c.tenue));
            if ui.button("-").on_hover_text("Alejar").clicked() {
                v.ancho = (v.ancho / 1.5).max(*ZOOM.start());
            }
            if ui.button("+").on_hover_text("Acercar").clicked() {
                v.ancho = (v.ancho * 1.5).min(*ZOOM.end());
            }
            if ui
                .button("Ver todo")
                .on_hover_text("Todas las muestras a lo ancho")
                .clicked()
            {
                let ancho = ui.available_width().max(200.0) / n as f32;
                v.ancho = ancho.clamp(*ZOOM.start(), *ZOOM.end());
            }
            if v.regla.is_some() && ui.button("Quitar regla").clicked() {
                v.regla = None;
            }
        });
        ui.label(
            RichText::new(if self.movil {
                "Toca una muestra para ver sus valores. Dos dedos acercan."
            } else {
                "Click en una muestra para fijar la regla; Ctrl + rueda acerca. Click en un bus \
                 para verlo bit a bit."
            })
            .size(11.0)
            .color(c.tenue),
        );
        ui.add_space(6.0);

        let alto = if self.movil { 36.0 } else { 30.0 };
        let fuente = FontId::monospace(12.0);
        let chica = FontId::monospace(10.0);
        let medir = |t: &str, f: &FontId| {
            ui.painter()
                .layout_no_wrap(t.to_string(), f.clone(), c.tinta)
                .size()
                .x
        };
        // Nombre y frecuencia de cada fila
        let rotulos: Vec<(String, Option<String>)> = filas
            .iter()
            .map(|f| match f {
                Fila::Bit { k, sangria } => {
                    let nombre = &ondas.senales[*k].0;
                    let nombre = if *sangria {
                        format!("  {nombre}")
                    } else {
                        nombre.clone()
                    };
                    (nombre, ondas.frecuencia(*k, self.frecuencia).map(en_hz))
                }
                Fila::Bus { base, bits } => {
                    let abierto = v.abiertos.contains(base);
                    let flecha = if abierto { "-" } else { "+" };
                    (
                        format!("{flecha} {base} ({} bits)", bits.len()),
                        Some("hex".into()),
                    )
                }
            })
            .collect();
        let ancho_nombres = rotulos
            .iter()
            .map(|(a, b)| medir(a, &fuente) + b.as_deref().map_or(0.0, |b| medir(b, &chica) + 12.0))
            .fold(60.0_f32, f32::max)
            + 20.0;
        let ancho_nombres = ancho_nombres.min(ui.available_width() * 0.45);
        let alto_total = filas.len() as f32 * alto;

        let mut abrir = None;
        let mut marcar = None;
        let mut zoom = 1.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // Columna de nombres (fija)
            let (r, resp) = ui.allocate_exact_size(vec2(ancho_nombres, alto_total), Sense::click());
            let p = ui.painter();
            for (i, ((nombre, hz), fila)) in rotulos.iter().zip(&filas).enumerate() {
                let fila_r = Rect::from_min_size(
                    pos2(r.left(), r.top() + i as f32 * alto),
                    vec2(r.width(), alto),
                );
                if i % 2 == 1 {
                    p.rect_filled(fila_r, 0.0, c.suave);
                }
                p.text(
                    fila_r.left_center() + vec2(4.0, 0.0),
                    Align2::LEFT_CENTER,
                    nombre,
                    fuente.clone(),
                    if matches!(fila, Fila::Bus { .. }) {
                        c.clave
                    } else {
                        c.tinta
                    },
                );
                if let Some(hz) = hz {
                    p.text(
                        fila_r.right_center() - vec2(10.0, 0.0),
                        Align2::RIGHT_CENTER,
                        hz,
                        chica.clone(),
                        c.tenue,
                    );
                }
            }
            if let Some(pos) = resp.interact_pointer_pos().filter(|_| resp.clicked()) {
                let i = ((pos.y - r.top()) / alto) as usize;
                if let Some(Fila::Bus { base, .. }) = filas.get(i) {
                    abrir = Some(base.clone());
                }
            }
            if filas.iter().any(|f| matches!(f, Fila::Bus { .. })) {
                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            }

            // Las ondas: se desplazan de lado y se quedan pegadas a lo más nuevo
            egui::ScrollArea::horizontal()
                .id_salt("ondas")
                .stick_to_right(true)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let ancho = (n as f32 * v.ancho).max(ui.available_width());
                    let (r, resp) = ui.allocate_exact_size(vec2(ancho, alto_total), Sense::click());
                    let p = ui.painter();
                    // Solo las muestras que se ven
                    let visible = ui.clip_rect();
                    let desde =
                        (((visible.left() - r.left()) / v.ancho).floor().max(0.0) as usize).min(n);
                    let hasta =
                        (((visible.right() - r.left()) / v.ancho).ceil().max(0.0) as usize).min(n);
                    let x_de = |s: usize| r.left() + s as f32 * v.ancho;
                    for i in (1..filas.len()).step_by(2) {
                        let y = r.top() + i as f32 * alto;
                        p.rect_filled(
                            Rect::from_x_y_ranges(visible.x_range(), y..=y + alto),
                            0.0,
                            c.suave,
                        );
                    }
                    // Flancos de subida del reloj del sistema: líneas tenues de arriba abajo
                    for s in desde.max(1)..hasta {
                        if ondas.muestras[s].reloj && !ondas.muestras[s - 1].reloj {
                            let x = x_de(s);
                            p.line_segment(
                                [pos2(x, r.top()), pos2(x, r.bottom())],
                                Stroke::new(1.0, c.linea),
                            );
                        }
                    }
                    for (i, fila) in filas.iter().enumerate() {
                        let arriba = r.top() + i as f32 * alto + 7.0;
                        let abajo = r.top() + (i + 1) as f32 * alto - 7.0;
                        // Tramos con el mismo valor: un solo dibujo por tramo
                        let mut s = desde;
                        while s < hasta {
                            let igual = |a: usize, b: usize| match fila {
                                Fila::Bit { k, .. } => {
                                    ondas.muestras[a].valores[*k] == ondas.muestras[b].valores[*k]
                                }
                                Fila::Bus { bits, .. } => {
                                    valor_bus(bits, &ondas.muestras[a])
                                        == valor_bus(bits, &ondas.muestras[b])
                                }
                            };
                            let fin = (s + 1..hasta).find(|&e| !igual(s, e)).unwrap_or(hasta);
                            let (x0, x1) = (x_de(s), x_de(fin));
                            match fila {
                                Fila::Bit { k, .. } => {
                                    let valor = ondas.muestras[s].valores[*k];
                                    tramo_bit(p, c, valor, x0, x1, arriba, abajo);
                                    // Subida o bajada respecto del tramo anterior
                                    if s > 0 && ondas.muestras[s - 1].valores[*k] != valor {
                                        p.line_segment(
                                            [pos2(x0, arriba), pos2(x0, abajo)],
                                            Stroke::new(1.0, c.tenue),
                                        );
                                    }
                                }
                                Fila::Bus { bits, .. } => {
                                    let valor = valor_bus(bits, &ondas.muestras[s]);
                                    tramo_bus(p, c, valor, x0, x1, arriba, abajo);
                                }
                            }
                            s = fin;
                        }
                    }

                    // La regla: la fija (click o toque) y la del mouse
                    let fija = v
                        .regla
                        .and_then(|m| m.checked_sub(primera))
                        .map(|s| s as usize)
                        .filter(|&s| s < n);
                    let encima = resp
                        .hover_pos()
                        .map(|q| ((q.x - r.left()) / v.ancho) as usize)
                        .filter(|&s| s < n);
                    for (s, color) in [(encima, c.tenue), (fija, c.lavanda)] {
                        let Some(s) = s else { continue };
                        let x = x_de(s) + v.ancho / 2.0;
                        p.line_segment(
                            [pos2(x, r.top()), pos2(x, r.bottom())],
                            Stroke::new(1.5, color),
                        );
                        for (i, fila) in filas.iter().enumerate() {
                            let texto = match fila {
                                Fila::Bit { k, .. } => {
                                    ondas.muestras[s].valores[*k].simbolo().to_string()
                                }
                                Fila::Bus { bits, .. } => valor_bus(bits, &ondas.muestras[s])
                                    .map_or("X".into(), |b| format!("{b:X}")),
                            };
                            let centro = pos2(x + 4.0, r.top() + (i as f32 + 0.5) * alto);
                            let g = p.layout_no_wrap(texto, chica.clone(), c.tinta);
                            let caja =
                                Rect::from_min_size(centro - vec2(0.0, g.size().y / 2.0), g.size())
                                    .expand2(vec2(3.0, 1.0));
                            p.rect(
                                caja,
                                3.0,
                                c.panel,
                                Stroke::new(1.0, color),
                                StrokeKind::Inside,
                            );
                            p.galley(caja.min + vec2(3.0, 1.0), g, c.tinta);
                        }
                    }
                    // Con el dedo no hay "encima": vale el lugar del toque
                    let tocada = resp
                        .interact_pointer_pos()
                        .filter(|_| resp.clicked())
                        .map(|q| ((q.x - r.left()) / v.ancho) as usize)
                        .filter(|&s| s < n);
                    if let Some(s) = tocada {
                        let m = primera + s as u64;
                        marcar = Some((v.regla != Some(m)).then_some(m));
                    }
                    if resp.hovered() {
                        zoom = ui.input(|i| i.zoom_delta());
                    }
                });
        });
        if let Some(base) = abrir
            && !v.abiertos.remove(&base)
        {
            v.abiertos.insert(base);
        }
        if let Some(m) = marcar {
            v.regla = m;
        }
        if zoom != 1.0 {
            v.ancho = (v.ancho * zoom).clamp(*ZOOM.start(), *ZOOM.end());
        }
    }
}

/// Un tramo de una onda de un bit: 1 arriba con relleno suave, 0 abajo, X y Z al medio
fn tramo_bit(p: &egui::Painter, c: &Paleta, v: Valor, x0: f32, x1: f32, arriba: f32, abajo: f32) {
    let medio = (arriba + abajo) / 2.0;
    match v {
        Valor::Uno => {
            p.rect_filled(
                Rect::from_x_y_ranges(x0..=x1, arriba..=abajo),
                0.0,
                c.uno.gamma_multiply(0.18),
            );
            p.line_segment(
                [pos2(x0, arriba), pos2(x1, arriba)],
                Stroke::new(2.0, c.uno),
            );
        }
        Valor::Cero => {
            p.line_segment(
                [pos2(x0, abajo), pos2(x1, abajo)],
                Stroke::new(1.6, c.tinta),
            );
        }
        Valor::X => {
            p.rect_filled(
                Rect::from_x_y_ranges(x0..=x1, arriba..=abajo),
                0.0,
                c.error.gamma_multiply(0.15),
            );
            p.line_segment(
                [pos2(x0, medio), pos2(x1, medio)],
                Stroke::new(2.0, c.error),
            );
        }
        Valor::Z => {
            p.line_segment(
                [pos2(x0, medio), pos2(x1, medio)],
                Stroke::new(2.0, c.lavanda),
            );
        }
    }
}

/// Un tramo de un bus: una cápsula con el valor en hexadecimal (si cabe)
fn tramo_bus(
    p: &egui::Painter,
    c: &Paleta,
    v: Option<u64>,
    x0: f32,
    x1: f32,
    arriba: f32,
    abajo: f32,
) {
    let r = Rect::from_x_y_ranges(x0 + 1.5..=(x1 - 1.5).max(x0 + 2.0), arriba..=abajo);
    let (relleno, borde) = match v {
        Some(_) => (c.lavanda_fondo, c.tinta),
        None => (c.error.gamma_multiply(0.15), c.error),
    };
    p.rect(r, 6.0, relleno, Stroke::new(1.2, borde), StrokeKind::Inside);
    let texto = v.map_or("X".to_string(), |b| format!("{b:X}"));
    let g = p.layout_no_wrap(texto, FontId::monospace(11.0), c.tinta);
    if g.size().x + 6.0 < r.width() {
        p.galley(r.center() - g.size() / 2.0, g, c.tinta);
    }
}
