use crate::model::{PartType, PipeNode, PipeNodeKind};
use crate::ui::{docs::*, theme::Palette, units::*};
use eframe::egui::{self, Ui};
use egui_snarl::{
    InPin, NodeId, OutPin, Snarl,
    ui::{PinInfo, SnarlViewer},
};
use std::collections::HashMap;

// Ширины колонок внутри блока, чтобы поля были выровнены по вертикали.
const SHORT_LABEL_WIDTH: f32 = 50.0;
const VALUE_WIDTH: f32 = 70.0;
const UNIT_WIDTH: f32 = 60.0;

fn labels_width(ui: &egui::Ui, labels: &[&str]) -> f32 {
    let font_id = egui::TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().text_color();
    labels
        .iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap((*label).to_owned(), font_id.clone(), color)
                .size()
                .x
        })
        .fold(0.0, f32::max)
        + 6.0
}

fn form_cell(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, ui.spacing().interact_size.y),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            // Фиксируем ширину ячейки, иначе она сжимается по содержимому
            // и следующие элементы строки начинаются в разных местах.
            ui.set_min_width(width);
            ui.set_max_width(width);
            add(ui);
        },
    );
}

fn unit_selector(
    ui: &mut egui::Ui,
    id: egui::Id,
    units: &[(f64, &str)],
    selected_idx: usize,
    new_idx: &mut usize,
) {
    form_cell(ui, UNIT_WIDTH, |ui| {
        if units.len() > 1 {
            egui::ComboBox::from_id_salt(id.with("combo"))
                .selected_text(units[selected_idx].1)
                .width(UNIT_WIDTH)
                .show_ui(ui, |ui| {
                    for (i, &(_, name)) in units.iter().enumerate() {
                        ui.selectable_value(new_idx, i, name);
                    }
                });
        } else if !units[selected_idx].1.is_empty() {
            ui.label(units[selected_idx].1);
        }
    });
}

fn ui_unit_input_with_width(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    val_si: &mut f64,
    units: &[(f64, &str)],
    default_idx: usize,
    label_width: f32,
) {
    let id = ui.make_persistent_id(id_salt);
    let selected_idx = ui.data_mut(|d| d.get_temp::<usize>(id).unwrap_or(default_idx));
    let mut new_idx = selected_idx;

    let (factor, _) = units[new_idx];

    ui.horizontal(|ui| {
        form_cell(ui, label_width, |ui| {
            ui.label(label);
        });

        let mut display_val = *val_si / factor;
        let height = ui.spacing().interact_size.y;
        if ui
            .add_sized(
                [VALUE_WIDTH, height],
                egui::DragValue::new(&mut display_val)
                    .speed(0.01)
                    .max_decimals(4),
            )
            .changed()
        {
            *val_si = display_val * factor; // Возвращаем в СИ
        }

        unit_selector(ui, id, units, selected_idx, &mut new_idx);
    });

    if new_idx != selected_idx {
        ui.data_mut(|d| d.insert_temp(id, new_idx));
    }
}

// Поле вывода
fn ui_unit_output(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    val_si: f64,
    units: &[(f64, &str)],
    default_idx: usize,
    decimals: usize,
) {
    let id = ui.make_persistent_id(id_salt);
    let selected_idx = ui.data_mut(|d| d.get_temp::<usize>(id).unwrap_or(default_idx));
    let mut new_idx = selected_idx;

    let (factor, _) = units[new_idx];

    ui.horizontal(|ui| {
        form_cell(ui, SHORT_LABEL_WIDTH, |ui| {
            ui.label(label);
        });
        form_cell(ui, VALUE_WIDTH, |ui| {
            ui.label(format!("{:.*}", decimals, val_si / factor));
        });
        unit_selector(ui, id, units, selected_idx, &mut new_idx);
    });

    if new_idx != selected_idx {
        ui.data_mut(|d| d.insert_temp(id, new_idx));
    }
}

pub struct NodeDrawResult {
    pub q: f64,
    pub p_in: f64,
    pub p_out: f64,
}
pub struct PipeViewer {
    pub results: HashMap<String, NodeDrawResult>,
}
impl SnarlViewer<PipeNode> for PipeViewer {
    fn connect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<PipeNode>) {
        snarl.connect(from.id, to.id);
    }

    fn disconnect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<PipeNode>) {
        snarl.disconnect(from.id, to.id);
    }

    fn title(&mut self, node: &PipeNode) -> String {
        node.name.to_owned()
    }

    // Видимые тела блоков
    fn has_body(&mut self, _: &PipeNode) -> bool {
        true
    }
    fn show_body(
        &mut self,
        node: NodeId,
        _: &[InPin],
        _: &[OutPin],
        ui: &mut Ui,
        snarl: &mut Snarl<PipeNode>,
    ) {
        use PartType::*;
        use PipeNodeKind::*;

        let field_labels: &[&str] = match &snarl[node].kind {
            Type(Pipe { .. }) => &["Длина:", "Диаметр:", "Шероховатость:"],
            Type(Fitting { .. }) => &["Диаметр:", "Сопротивление:"],
            Type(ValveKv { .. }) => &["Kv/Cv:"],
            Type(Orifice { .. }) => &["Диаметр наружный:", "Диаметр внутренний:"],
            Type(Elbow { .. }) => &[
                "Диаметр:",
                "Угол (градус):",
                "Радиус поворота / диаметр:",
            ],
            Type(SuddenExpansion { .. }) | Type(SmoothExpansion { .. }) => {
                &["Диаметр начальный:", "Диаметр конечный:", "Угол (градус):"]
            }
            Type(HeightDrop { .. }) => &["Δh:"],
            Type(PressureDrop { .. }) => &["ΔP:"],
            PipeNodeKind::PressureDifference { .. } => &["ΔP:"],
            PipeNodeKind::Pump { .. } => &["Q 1:", "H 1:"],
        };
        let label_width = labels_width(ui, field_labels);

        ui.set_max_width(340.0);

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                form_cell(ui, label_width, |ui| {
                    ui.label("Имя:");
                });
                let height = ui.spacing().interact_size.y;
                ui.add_sized(
                    [VALUE_WIDTH + UNIT_WIDTH + ui.spacing().item_spacing.x, height],
                    egui::TextEdit::singleline(&mut snarl[node].name),
                );
            });
            ui.add_space(6.0);

            match &mut snarl[node].kind {
                Type(Pipe { l, d, r }) => {
                    ui_unit_input_with_width(ui, (node, "l"), "Длина:", l, UNITS_LENGTH, 0, label_width);
                    ui_unit_input_with_width(ui, (node, "d"), "Диаметр:", d, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "r"), "Шероховатость:", r, UNITS_LENGTH, 2, label_width);
                }
                Type(Fitting { d, z }) => {
                    ui_unit_input_with_width(ui, (node, "d"), "Диаметр:", d, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "z"), "Сопротивление:", z, UNITS_NONE, 0, label_width);
                }
                Type(ValveKv { kv }) => {
                    ui_unit_input_with_width(ui, (node, "kv"), "Kv/Cv:", kv, UNITS_KV, 0, label_width);
                }
                Type(Orifice { d1, d0 }) => {
                    ui_unit_input_with_width(ui, (node, "d1"), "Диаметр наружный:", d1, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "d0"), "Диаметр внутренний:", d0, UNITS_LENGTH, 2, label_width);
                }
                Type(Elbow { d, angle, r_d }) => {
                    ui_unit_input_with_width(ui, (node, "d"), "Диаметр:", d, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "angle"), "Угол (градус):", angle, UNITS_NONE, 0, label_width);
                    ui_unit_input_with_width(ui, (node, "r_d"), "Радиус поворота / диаметр:", r_d, UNITS_NONE, 0, label_width);
                }
                Type(SuddenExpansion { d1, d2 }) => {
                    ui_unit_input_with_width(ui, (node, "d1"), "Диаметр начальный:", d1, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "d2"), "Диаметр конечный:", d2, UNITS_LENGTH, 2, label_width);
                }
                Type(SmoothExpansion { d1, d2, angle }) => {
                    ui_unit_input_with_width(ui, (node, "d1"), "Диаметр начальный:", d1, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "d2"), "Диаметр конечный:", d2, UNITS_LENGTH, 2, label_width);
                    ui_unit_input_with_width(ui, (node, "angle"), "Угол (градус):", angle, UNITS_LENGTH, 0, label_width);
                }
                Type(HeightDrop { dh }) => {
                    ui_unit_input_with_width(ui, (node, "dh"), "Δh:", dh, UNITS_LENGTH, 0, label_width);
                }
                Type(PressureDrop { dp }) => {
                    ui_unit_input_with_width(ui, (node, "dp"), "ΔP:", dp, UNITS_PRESSURE, 1, label_width);
                }
                PipeNodeKind::PressureDifference { dp } => {
                    ui.label("Граничное условие:");
                    ui_unit_input_with_width(ui, (node, "dp"), "ΔP:", dp, UNITS_PRESSURE, 1, label_width);
                    ui.label(format!(
                        "Напор источника: {:.2} м",
                        *dp / (crate::model::RHO * crate::model::G_GRAV)
                    ));
                }
                PipeNodeKind::Pump { points } => {
                    ui.label("Рабочие точки:");
                    for (i, (q, h)) in points.iter_mut().enumerate() {
                        ui.group(|ui| {
                            ui_unit_input_with_width(
                                ui,
                                (node, "q", i),
                                format!("Q {}:", i + 1).as_str(),
                                q,
                                UNITS_FLOW,
                                0,
                                label_width,
                            );
                            ui_unit_input_with_width(
                                ui,
                                (node, "h", i),
                                format!("H {}:", i + 1).as_str(),
                                h,
                                UNITS_LENGTH,
                                0,
                                label_width,
                            );
                        });
                    }
                }
            }

            if let Some(res) = self.results.get(&snarl[node].name) {
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Результаты расчёта").strong());

                    ui_unit_output(ui, (node, "res_q"), "Q:", res.q, UNITS_FLOW, 0, 4);
                    ui_unit_output(ui, (node, "res_pin"), "P вх:", res.p_in, UNITS_PRESSURE, 1, 1);
                    ui_unit_output(ui, (node, "res_pout"), "P вых:", res.p_out, UNITS_PRESSURE, 1, 1);
                });
            }
        });
    }

    // 1 входной пин для каждого блока кроме источников (насос / перепад давления)
    fn inputs(&mut self, node: &PipeNode) -> usize {
        match &node.kind {
            PipeNodeKind::Pump { .. } | PipeNodeKind::PressureDifference { .. } => 0,
            _ => 1,
        }
    }
    #[allow(refining_impl_trait)]
    fn show_input(
        &mut self,
        _pin: &InPin,
        ui: &mut egui::Ui,
        _snarl: &mut Snarl<PipeNode>,
    ) -> PinInfo {
        let palette = Palette::for_theme(ui.visuals().dark_mode);
        PinInfo::square()
            .with_fill(palette.pin_input)
            .with_stroke(egui::Stroke::NONE)
    }

    // 1 выходной пин для каждого блока
    fn outputs(&mut self, _node: &PipeNode) -> usize {
        1
    }
    #[allow(refining_impl_trait)]
    fn show_output(
        &mut self,
        _pin: &OutPin,
        ui: &mut egui::Ui,
        _snarl: &mut Snarl<PipeNode>,
    ) -> PinInfo {
        let palette = Palette::for_theme(ui.visuals().dark_mode);
        PinInfo::triangle()
            .with_fill(palette.pin_output)
            .with_stroke(egui::Stroke::NONE)
    }

    // Действия на элементе - убрать и копировать
    fn has_node_menu(&mut self, _: &PipeNode) -> bool {
        true
    }
    fn show_node_menu(
        &mut self,
        node: NodeId,
        _: &[InPin],
        _: &[OutPin],
        ui: &mut Ui,
        snarl: &mut Snarl<PipeNode>,
    ) {
        if ui.button("Копировать элемент").clicked() {
            let mut cloned_node = snarl[node].clone();
            cloned_node.name = format!("{} (копия)", cloned_node.name);

            let old_pos = if let Some(node_info) = snarl.get_node_info(node) {
                node_info.pos
            } else {
                egui::Pos2::ZERO
            };
            let new_pos = old_pos + egui::vec2(50.0, 50.0);

            snarl.insert_node(new_pos, cloned_node);

            ui.close();
        }
        if ui.button("Убрать элемент").clicked() {
            snarl.remove_node(node);
            ui.close();
        }
    }

    // Действия на поле - добавить элемент каждого типа
    fn has_graph_menu(&mut self, _: egui::Pos2, _: &mut Snarl<PipeNode>) -> bool {
        true
    }
    fn show_graph_menu(&mut self, pos: egui::Pos2, ui: &mut Ui, snarl: &mut Snarl<PipeNode>) {
        ui.label("Добавить элемент");
        let idx = snarl.node_ids().count() + 1;

        use PartType::*;
        use PipeNodeKind::*;

        let mut add_btn = |ui: &mut egui::Ui, label: &str, kind: PipeNodeKind| {
            let response = ui.button(label);

            response.clone().on_hover_ui(|ui| show_tooltip(ui, label));

            if response.clicked() {
                let is_source = matches!(label, "Насос" | "Известный перепад давления");
                let name = if is_source {
                    label.to_owned()
                } else {
                    format!("{label} {idx}")
                };

                snarl.insert_node(pos, PipeNode { name, kind });
                ui.close();
            }
        };

        add_btn(
            ui,
            "Насос",
            Pump {
                points: [(0.01, 20.0), (0.02, 15.0), (0.03, 5.0)],
            },
        );
        add_btn(
            ui,
            "Известный перепад давления",
            PressureDifference { dp: 100000.0 },
        );
        add_btn(
            ui,
            "Труба",
            Type(Pipe {
                l: 1.0,
                d: 0.1,
                r: 0.0001,
            }),
        );
        ui.menu_button("Арматура и фитинги", |ui| {
            add_btn(
                ui,
                "Местное сопротивление",
                Type(Fitting { d: 0.1, z: 1.0 }),
            );
            add_btn(ui, "Клапан типа \"Рей\"", Type(Fitting { d: 0.1, z: 3.4 }));
            add_btn(ui, "Клапан штампованный", Type(Fitting { d: 0.1, z: 7.8 }));
            add_btn(ui, "Задвижка клинкетная", Type(Fitting { d: 0.1, z: 0.2 }));
            add_btn(
                ui,
                "Задвижка с рычажным затвором",
                Type(Fitting { d: 0.1, z: 0.75 }),
            );
            add_btn(ui, "Клапан по Kv", Type(ValveKv { kv: 10.0 }));
            add_btn(ui, "Диафрагма", Type(Orifice { d1: 0.1, d0: 0.01 }));
            add_btn(
                ui,
                "Поворотное колено",
                Type(Elbow {
                    d: 0.1,
                    angle: 90.0,
                    r_d: 10.0,
                }),
            );
        });
        ui.menu_button("Изменение сечения", |ui| {
            add_btn(ui, "Резкое", Type(SuddenExpansion { d1: 0.1, d2: 0.2 }));
            add_btn(
                ui,
                "Гладкое",
                Type(SmoothExpansion {
                    d1: 0.1,
                    d2: 0.2,
                    angle: 15.0,
                }),
            );
        });
        ui.menu_button("Условия среды", |ui| {
            add_btn(ui, "Перепад высоты", Type(HeightDrop { dh: 1.0 }));
            add_btn(ui, "Падение давления", Type(PressureDrop { dp: 1000.0 }));
        });
    }
}
