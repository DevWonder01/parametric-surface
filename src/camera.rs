#![forbid(unsafe_code)]

use macroquad::prelude::*;

pub struct OrbitCamera {
    pub target: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub auto_rotate: bool,
    pub auto_rotate_speed: f32,
    pub auto_pitch_wobble: bool,
    pub wobble_speed: f32,
    pub wobble_amplitude: f32,
    pub fov: f32,

    // Smooth camera interpolation
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub target_distance: f32,

    // Drag tracking
    is_dragging: bool,
    last_mouse_pos: Vec2,
    time_elapsed: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: vec3(0.0, 0.0, 0.0),
            distance: 14.0,
            yaw: 0.6,
            pitch: 0.45,
            auto_rotate: true,
            auto_rotate_speed: 0.35,
            auto_pitch_wobble: true,
            wobble_speed: 0.6,
            wobble_amplitude: 0.15,
            fov: 45.0,
            target_yaw: 0.6,
            target_pitch: 0.45,
            target_distance: 14.0,
            is_dragging: false,
            last_mouse_pos: vec2(0.0, 0.0),
            time_elapsed: 0.0,
        }
    }
}

impl OrbitCamera {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn update(&mut self, dt: f32, ui_wants_pointer: bool) {
        self.time_elapsed += dt;

        // Auto-rotation logic
        if self.auto_rotate && !self.is_dragging {
            self.target_yaw += self.auto_rotate_speed * dt;
            if self.auto_pitch_wobble {
                let base_pitch = 0.45;
                self.target_pitch = base_pitch + (self.time_elapsed * self.wobble_speed).sin() * self.wobble_amplitude;
            }
        }

        // Mouse interactions if UI is not capturing mouse
        if !ui_wants_pointer {
            let (mx, my) = mouse_position();
            let mouse_pos = vec2(mx, my);

            // Orbit drag (Left mouse button or Middle mouse button)
            if is_mouse_button_pressed(MouseButton::Left) {
                self.is_dragging = true;
                self.last_mouse_pos = mouse_pos;
            }

            if is_mouse_button_down(MouseButton::Left) && self.is_dragging {
                let delta = mouse_pos - self.last_mouse_pos;
                let sensitivity = 0.005;
                if delta.x.is_finite() && delta.y.is_finite() {
                    self.target_yaw += delta.x * sensitivity;
                    self.target_pitch -= delta.y * sensitivity;
                }
                self.last_mouse_pos = mouse_pos;
            }

            if is_mouse_button_released(MouseButton::Left) {
                self.is_dragging = false;
            }

            // Scroll zoom
            let wheel = mouse_wheel().1;
            if wheel != 0.0 && wheel.is_finite() {
                let zoom_factor = if wheel > 0.0 { 0.9 } else { 1.1 };
                self.target_distance = (self.target_distance * zoom_factor).clamp(3.0, 45.0);
            }
        } else {
            self.is_dragging = false;
        }

        // Clamp pitch to avoid gimbal lock flip at poles
        self.target_pitch = self.target_pitch.clamp(-1.45, 1.45);
        self.fov = self.fov.clamp(15.0, 100.0);

        // Damping interpolation
        let damp = (15.0 * dt).clamp(0.0, 1.0);
        self.yaw += (self.target_yaw - self.yaw) * damp;
        self.pitch += (self.target_pitch - self.pitch) * damp;
        self.distance += (self.target_distance - self.distance) * damp;
    }

    pub fn position(&self) -> Vec3 {
        let cos_p = self.pitch.cos();
        let x = self.target.x + self.distance * cos_p * self.yaw.sin();
        let y = self.target.y + self.distance * self.pitch.sin();
        let z = self.target.z + self.distance * cos_p * self.yaw.cos();
        vec3(x, y, z)
    }

    pub fn to_macroquad_camera(&self) -> Camera3D {
        Camera3D {
            position: self.position(),
            target: self.target,
            up: vec3(0.0, 1.0, 0.0),
            fovy: self.fov,
            aspect: None,
            projection: Projection::Perspective,
            render_target: None,
            viewport: None,
            z_near: 0.01,
            z_far: 1000.0,
        }
    }
}
