mod camera;
mod parametric;

use camera::OrbitCamera;
use parametric::{ColorPalette, ParametricSurfaceConfig};
use macroquad::prelude::*;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Theme {
    LightPoster,
    DarkGlass,
}

struct AppState {
    camera: OrbitCamera,
    surface_config: ParametricSurfaceConfig,
    theme: Theme,
    show_hud: bool,
    show_ui: bool,
    mesh_vert_count: usize,
    mesh_tri_count: usize,
    fps: i32,
    fps_timer: f32,
    frame_count: i32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            camera: OrbitCamera::new(),
            surface_config: ParametricSurfaceConfig::default(),
            theme: Theme::LightPoster,
            show_hud: true,
            show_ui: true,
            mesh_vert_count: 0,
            mesh_tri_count: 0,
            fps: 60,
            fps_timer: 0.0,
            frame_count: 0,
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Parametric Surface 3D - SciVision Simulation Engine".to_string(),
        window_width: 1280,
        window_height: 850,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut state = AppState::default();

    loop {
        let dt = get_frame_time();

        // FPS calculation
        state.fps_timer += dt;
        state.frame_count += 1;
        if state.fps_timer >= 0.5 {
            state.fps = (state.frame_count as f32 / state.fps_timer).round() as i32;
            state.fps_timer = 0.0;
            state.frame_count = 0;
        }

        // Global key bindings
        if is_key_pressed(KeyCode::Space) {
            state.camera.auto_rotate = !state.camera.auto_rotate;
        }
        if is_key_pressed(KeyCode::R) {
            state.camera.reset();
            state.surface_config = ParametricSurfaceConfig::default();
        }
        if is_key_pressed(KeyCode::H) {
            state.show_hud = !state.show_hud;
        }

        // Render Floating Egui Control Window and capture pointer state
        let mut ui_wants_pointer = false;
        if state.show_ui {
            egui_macroquad::ui(|egui_ctx| {
                ui_wants_pointer = egui_ctx.wants_pointer_input() || egui_ctx.is_pointer_over_area();
                render_egui_ui_inner(egui_ctx, &mut state);
            });
        }

        // Camera update
        state.camera.update(dt, ui_wants_pointer);

        // Build 3D Mesh
        let camera_pos = state.camera.position();
        let mesh = state.surface_config.build_mesh(camera_pos);
        state.mesh_vert_count = mesh.vertices.len();
        state.mesh_tri_count = mesh.indices.len() / 3;

        // Generate wireframe grid isolines
        let isolines = state.surface_config.generate_isolines();

        // Background color according to theme
        let bg_color = match state.theme {
            Theme::LightPoster => Color::new(0.95, 0.94, 0.91, 1.0), // Warm beige paper tone
            Theme::DarkGlass => Color::new(0.06, 0.08, 0.12, 1.0),   // Deep dark slate
        };
        clear_background(bg_color);

        // 3D Rendering Pass
        set_camera(&state.camera.to_macroquad_camera());

        // Render Surface Mesh
        draw_mesh(&mesh);

        // Render Isolines / Wireframe
        if state.surface_config.draw_wireframe {
            let line_color = match state.theme {
                Theme::LightPoster => state.surface_config.wireframe_color,
                Theme::DarkGlass => Color::from_rgba(180, 220, 255, 160),
            };
            for (p1, p2) in isolines {
                draw_line_3d(p1, p2, line_color);
            }
        }

        // Render Subtle Axes at origin
        draw_line_3d(vec3(0.0, 0.0, 0.0), vec3(1.5, 0.0, 0.0), RED);
        draw_line_3d(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.5, 0.0), GREEN);
        draw_line_3d(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 1.5), BLUE);

        // Reset to 2D screen space rendering
        set_default_camera();

        // Render Scientific Poster Header & Formula Badge (HUD)
        if state.show_hud {
            render_poster_hud(&state);
        }

        egui_macroquad::draw();

        next_frame().await;
    }
}

/// Draws clean HUD banner matching poster style from image
fn render_poster_hud(state: &AppState) {
    let screen_w = screen_width();
    let is_dark = state.theme == Theme::DarkGlass;

    // Top Title Badge
    let banner_w = 260.0;
    let banner_h = 38.0;
    let banner_x = (screen_w - banner_w) * 0.5;
    let banner_y = 15.0;

    let banner_bg = if is_dark {
        Color::new(0.15, 0.18, 0.25, 0.85)
    } else {
        Color::new(0.96, 0.82, 0.35, 0.95) // Soft golden badge like the poster image
    };

    draw_rectangle(banner_x, banner_y, banner_w, banner_h, banner_bg);
    draw_rectangle_lines(banner_x, banner_y, banner_w, banner_h, 1.5, if is_dark { Color::new(0.4, 0.6, 0.9, 0.8) } else { Color::new(0.8, 0.65, 0.1, 0.9) });

    let title = "Parametric Surface";
    let font_size = 24.0;
    let text_dim = measure_text(title, None, font_size as u16, 1.0);
    let text_x = banner_x + (banner_w - text_dim.width) * 0.5;
    let text_y = banner_y + (banner_h + text_dim.height) * 0.5 - 2.0;

    draw_text(title, text_x, text_y, font_size, if is_dark { WHITE } else { Color::new(0.1, 0.1, 0.1, 1.0) });

    // Mathematical Formula Card (Top Left)
    let card_x = 20.0;
    let card_y = 20.0;
    let card_w = 270.0;
    let card_h = 210.0;

    let card_bg = if is_dark {
        Color::new(0.10, 0.12, 0.18, 0.85)
    } else {
        Color::new(0.98, 0.97, 0.94, 0.90)
    };

    draw_rectangle(card_x, card_y, card_w, card_h, card_bg);
    draw_rectangle_lines(card_x, card_y, card_w, card_h, 1.0, if is_dark { Color::new(0.2, 0.3, 0.45, 0.6) } else { Color::new(0.8, 0.78, 0.72, 0.8) });

    let text_col = if is_dark { Color::new(0.9, 0.92, 0.95, 1.0) } else { Color::new(0.15, 0.15, 0.15, 1.0) };
    let math_col = if is_dark { Color::new(0.4, 0.8, 1.0, 1.0) } else { Color::new(0.05, 0.3, 0.7, 1.0) };

    let cfg = &state.surface_config;
    draw_text(&format!("{:.1} <= u <= {:.1}", cfg.u_min, cfg.u_max), card_x + 15.0, card_y + 30.0, 19.0, text_col);
    draw_text(&format!("{:.1} <= v <= {:.1}", cfg.v_min, cfg.v_max), card_x + 15.0, card_y + 55.0, 19.0, text_col);

    // Dynamic parametric formulas
    draw_text(&format!("x = v · cos( u / {:.1} )", cfg.param_a), card_x + 35.0, card_y + 95.0, 18.0, math_col);
    draw_text(&format!("y = u · cos( v / {:.1} )", cfg.param_b), card_x + 35.0, card_y + 125.0, 18.0, math_col);
    let freq_str = if (cfg.freq_c - 1.0).abs() < 0.01 { "".to_string() } else { format!("{:.1} · ", cfg.freq_c) };
    let amp_str = if (cfg.amplitude_z - 1.0).abs() < 0.01 { "".to_string() } else { format!("{:.1} · ", cfg.amplitude_z) };
    draw_text(&format!("z = {}sin({}(u² - v²))", amp_str, freq_str), card_x + 35.0, card_y + 155.0, 18.0, math_col);

    // Left bracket graphic `{`
    draw_line(card_x + 22.0, card_y + 80.0, card_x + 22.0, card_y + 165.0, 2.0, math_col);
    draw_line(card_x + 22.0, card_y + 122.5, card_x + 16.0, card_y + 122.5, 2.0, math_col);

    // Help Footer Hint
    draw_text("[Space] Auto-Rotate | [Drag] Orbit | [Scroll] Zoom | [R] Reset | [H] HUD", card_x + 15.0, card_y + 195.0, 12.0, if is_dark { Color::new(0.6, 0.65, 0.75, 0.9) } else { Color::new(0.45, 0.45, 0.45, 0.9) });
}

/// Floating egui controls window content
fn render_egui_ui_inner(egui_ctx: &egui::Context, state: &mut AppState) {
    egui::Window::new("Parametric Surface Control Studio")
        .default_pos([screen_width() - 360.0, 20.0])
        .default_width(330.0)
        .resizable(true)
        .show(egui_ctx, |ui| {
            ui.heading("SciVision 3D Explorer");
            ui.separator();

            // Theme & Presets
            ui.horizontal(|ui| {
                ui.label("Theme:");
                if ui.selectable_label(state.theme == Theme::LightPoster, "Light Poster").clicked() {
                    state.theme = Theme::LightPoster;
                }
                if ui.selectable_label(state.theme == Theme::DarkGlass, "Dark Glass").clicked() {
                    state.theme = Theme::DarkGlass;
                }
            });

            // Auto-Rotation controls
            ui.collapsing("Auto-Rotation & Camera Controls", |ui| {
                ui.checkbox(&mut state.camera.auto_rotate, "Enable Auto-Rotation");
                
                if state.camera.auto_rotate {
                    ui.add(egui::Slider::new(&mut state.camera.auto_rotate_speed, 0.0..=2.0).text("Rotation Speed (rad/s)"));
                    ui.checkbox(&mut state.camera.auto_pitch_wobble, "Organic Pitch Wobble");
                    if state.camera.auto_pitch_wobble {
                        ui.add(egui::Slider::new(&mut state.camera.wobble_speed, 0.1..=2.0).text("Wobble Speed"));
                        ui.add(egui::Slider::new(&mut state.camera.wobble_amplitude, 0.02..=0.4).text("Wobble Amplitude"));
                    }
                }

                ui.add(egui::Slider::new(&mut state.camera.fov, 20.0..=90.0).text("Camera FOV"));

                if ui.button("Reset View Angle").clicked() {
                    state.camera.reset();
                }
            });

            // Surface Parameters & Domain
            ui.collapsing("Parameter Domain (u, v)", |ui| {
                ui.label("Parameters u and v define coordinates across the surface.");
                
                ui.horizontal(|ui| {
                    ui.label("u range:");
                    ui.add(egui::DragValue::new(&mut state.surface_config.u_min).speed(0.1).range(-20.0..=-0.5));
                    ui.label("to");
                    ui.add(egui::DragValue::new(&mut state.surface_config.u_max).speed(0.1).range(0.5..=20.0));
                });

                ui.horizontal(|ui| {
                    ui.label("v range:");
                    ui.add(egui::DragValue::new(&mut state.surface_config.v_min).speed(0.1).range(-20.0..=-0.5));
                    ui.label("to");
                    ui.add(egui::DragValue::new(&mut state.surface_config.v_max).speed(0.1).range(0.5..=20.0));
                });

                ui.add(egui::Slider::new(&mut state.surface_config.res_u, 20..=180).text("Grid Res (u x v)"));
                state.surface_config.res_v = state.surface_config.res_u; // Keep square grid symmetry
            });

            // Mathematical Formula Modifiers
            ui.collapsing("Formula Modifiers", |ui| {
                ui.label("Adjust equation coefficients:");
                ui.add(egui::Slider::new(&mut state.surface_config.param_a, 0.5..=6.0).text("a in cos(u/a)"));
                ui.add(egui::Slider::new(&mut state.surface_config.param_b, 0.5..=6.0).text("b in cos(v/b)"));
                ui.add(egui::Slider::new(&mut state.surface_config.freq_c, 0.1..=3.0).text("Frequency c in sin(c(u^2-v^2))"));
                ui.add(egui::Slider::new(&mut state.surface_config.amplitude_z, 0.1..=3.0).text("Height Scale A"));

                if ui.button("Reset Formula Defaults").clicked() {
                    state.surface_config.param_a = 2.0;
                    state.surface_config.param_b = 2.0;
                    state.surface_config.freq_c = 1.0;
                    state.surface_config.amplitude_z = 1.0;
                }
            });

            // Visual Aesthetics & Color Palettes
            ui.collapsing("Visual Aesthetics & Shading", |ui| {
                egui::ComboBox::from_label("Color Palette")
                    .selected_text(state.surface_config.palette.name())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::SciVisionBlue, ColorPalette::SciVisionBlue.name());
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::NeonCyberpunk, ColorPalette::NeonCyberpunk.name());
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::Viridis, ColorPalette::Viridis.name());
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::GoldenObsidian, ColorPalette::GoldenObsidian.name());
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::EmeraldMint, ColorPalette::EmeraldMint.name());
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::CurvatureHeatmap, ColorPalette::CurvatureHeatmap.name());
                        ui.selectable_value(&mut state.surface_config.palette, ColorPalette::WireframeOnly, ColorPalette::WireframeOnly.name());
                    });

                ui.add(egui::Slider::new(&mut state.surface_config.opacity, 0.1..=1.0).text("Surface Opacity"));
                ui.checkbox(&mut state.surface_config.double_sided, "Double-Sided Lighting");

                ui.separator();
                ui.checkbox(&mut state.surface_config.draw_wireframe, "Show Parameter Isolines (Grid)");
                if state.surface_config.draw_wireframe {
                    ui.add(egui::Slider::new(&mut state.surface_config.wireframe_density, 1..=10).text("Isoline Step Density"));
                }

                ui.separator();
                ui.label("Lighting Engine:");
                ui.add(egui::Slider::new(&mut state.surface_config.ambient_light, 0.0..=1.0).text("Ambient"));
                ui.add(egui::Slider::new(&mut state.surface_config.diffuse_light, 0.0..=1.0).text("Diffuse"));
                ui.add(egui::Slider::new(&mut state.surface_config.specular_light, 0.0..=1.0).text("Specular"));
                ui.add(egui::Slider::new(&mut state.surface_config.shininess, 4.0..=128.0).text("Shininess"));
            });

            // Mathematical Explanation (Prompt breakdown)
            ui.collapsing("Mathematical Principles", |ui| {
                ui.colored_label(egui::Color32::LIGHT_BLUE, "What is a Parametric Surface?");
                ui.label("A parametric surface maps two independent parameters (u, v) into 3D space (x, y, z).");
                
                ui.add_space(4.0);
                ui.colored_label(egui::Color32::YELLOW, "Spreading Pattern (x):");
                ui.label("x = v * cos(u/2). Larger v pushes points horizontally, while cos(u/2) oscillates smooth back-and-forth waves.");

                ui.add_space(4.0);
                ui.colored_label(egui::Color32::YELLOW, "Symmetric Balance (y):");
                ui.label("y = u * cos(v/2). Swapping roles of u and v creates star-like multi-fold 3D symmetry.");

                ui.add_space(4.0);
                ui.colored_label(egui::Color32::YELLOW, "Oscillating Folds & Height (z):");
                ui.label("z = sin(u^2 - v^2). Produces rapid spatial oscillations forming the pointed tips and self-intersecting layers.");
            });

            // Stats & Performance
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!("FPS: {}", state.fps));
                ui.separator();
                ui.label(format!("Tris: {}", state.mesh_tri_count));
                ui.separator();
                ui.label(format!("Verts: {}", state.mesh_vert_count));
            });
        });
}
