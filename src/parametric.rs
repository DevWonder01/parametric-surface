#![forbid(unsafe_code)]

use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorPalette {
    SciVisionBlue,
    NeonCyberpunk,
    Viridis,
    GoldenObsidian,
    EmeraldMint,
    CurvatureHeatmap,
    WireframeOnly,
}

impl ColorPalette {
    pub fn name(&self) -> &'static str {
        match self {
            ColorPalette::SciVisionBlue => "SciVision Blue (Classic Poster)",
            ColorPalette::NeonCyberpunk => "Neon Cyberpunk",
            ColorPalette::Viridis => "Viridis Thermal",
            ColorPalette::GoldenObsidian => "Golden Obsidian",
            ColorPalette::EmeraldMint => "Emerald & Mint",
            ColorPalette::CurvatureHeatmap => "Curvature Heatmap",
            ColorPalette::WireframeOnly => "Monochrome Wireframe",
        }
    }
}

pub struct ParametricSurfaceConfig {
    pub u_min: f32,
    pub u_max: f32,
    pub v_min: f32,
    pub v_max: f32,
    pub res_u: usize,
    pub res_v: usize,

    // Formula modifiers
    pub param_a: f32, // Divisor for u in cos(u/a)
    pub param_b: f32, // Divisor for v in cos(v/b)
    pub freq_c: f32,  // Frequency multiplier for sin(c*(u^2 - v^2))
    pub amplitude_z: f32, // Height scale A

    // Visuals
    pub palette: ColorPalette,
    pub draw_wireframe: bool,
    pub wireframe_density: usize,
    pub wireframe_color: Color,
    pub opacity: f32,
    pub double_sided: bool,

    // Lighting
    pub light_dir: Vec3,
    pub ambient_light: f32,
    pub diffuse_light: f32,
    pub specular_light: f32,
    pub shininess: f32,
}

impl Default for ParametricSurfaceConfig {
    fn default() -> Self {
        Self {
            u_min: -5.0,
            u_max: 5.0,
            v_min: -5.0,
            v_max: 5.0,
            res_u: 60,
            res_v: 60,
            param_a: 2.0,
            param_b: 2.0,
            freq_c: 1.0,
            amplitude_z: 1.0,
            palette: ColorPalette::SciVisionBlue,
            draw_wireframe: true,
            wireframe_density: 4,
            wireframe_color: Color::from_rgba(15, 30, 70, 200),
            opacity: 0.92,
            double_sided: true,
            light_dir: vec3(0.6, 0.8, 0.5).normalize(),
            ambient_light: 0.35,
            diffuse_light: 0.65,
            specular_light: 0.4,
            shininess: 32.0,
        }
    }
}

pub struct SurfacePoint {
    pub pos: Vec3,
    pub normal: Vec3,
    pub u: f32,
    pub v: f32,
}

impl ParametricSurfaceConfig {
    /// Sanitize all dynamic configuration values to guarantee memory safety & numerical stability
    pub fn sanitize(&mut self) {
        if !self.u_min.is_finite() { self.u_min = -5.0; }
        if !self.u_max.is_finite() { self.u_max = 5.0; }
        if !self.v_min.is_finite() { self.v_min = -5.0; }
        if !self.v_max.is_finite() { self.v_max = 5.0; }

        if self.u_min >= self.u_max {
            self.u_min = -5.0;
            self.u_max = 5.0;
        }
        if self.v_min >= self.v_max {
            self.v_min = -5.0;
            self.v_max = 5.0;
        }

        self.u_min = self.u_min.clamp(-20.0, -0.1);
        self.u_max = self.u_max.clamp(0.1, 20.0);
        self.v_min = self.v_min.clamp(-20.0, -0.1);
        self.v_max = self.v_max.clamp(0.1, 20.0);

        self.res_u = self.res_u.clamp(10, 120);
        self.res_v = self.res_u; // Keep square symmetry

        if !self.param_a.is_finite() || self.param_a.abs() < 0.1 { self.param_a = 2.0; }
        if !self.param_b.is_finite() || self.param_b.abs() < 0.1 { self.param_b = 2.0; }
        if !self.freq_c.is_finite() { self.freq_c = 1.0; }
        if !self.amplitude_z.is_finite() { self.amplitude_z = 1.0; }

        self.param_a = self.param_a.clamp(0.1, 10.0);
        self.param_b = self.param_b.clamp(0.1, 10.0);
        self.freq_c = self.freq_c.clamp(0.01, 5.0);
        self.amplitude_z = self.amplitude_z.clamp(0.01, 5.0);

        self.opacity = self.opacity.clamp(0.05, 1.0);
        self.wireframe_density = self.wireframe_density.clamp(1, 10);
    }

    /// Compute 3D position r(u,v)
    pub fn evaluate_pos(&self, u: f32, v: f32) -> Vec3 {
        let x = v * (u / self.param_a).cos();
        let y = u * (v / self.param_b).cos();
        let z = self.amplitude_z * (self.freq_c * (u * u - v * v)).sin();
        vec3(x, z, y) // Mapping z to Y-up in 3D world space for intuitive viewing
    }

    /// Compute 3D position and analytical normal vector using partial derivatives
    pub fn evaluate_point(&self, u: f32, v: f32) -> SurfacePoint {
        let pos = self.evaluate_pos(u, v);

        let a = self.param_a;
        let b = self.param_b;
        let c = self.freq_c;
        let amp = self.amplitude_z;

        // Partial derivative dr/du = (dx/du, dz/du, dy/du)
        let dx_du = -v * (1.0 / a) * (u / a).sin();
        let dy_du = (v / b).cos();
        let dz_du = amp * c * 2.0 * u * (c * (u * u - v * v)).cos();
        let r_u = vec3(dx_du, dz_du, dy_du);

        // Partial derivative dr/dv = (dx/dv, dz/dv, dy/dv)
        let dx_dv = (u / a).cos();
        let dy_dv = -u * (1.0 / b) * (v / b).sin();
        let dz_dv = amp * c * (-2.0 * v) * (c * (u * u - v * v)).cos();
        let r_v = vec3(dx_dv, dz_dv, dy_dv);

        // Surface normal N = (dr/du) x (dr/dv)
        let mut normal = r_u.cross(r_v);
        if normal.length_squared() > 1e-8 {
            normal = normal.normalize();
        } else {
            normal = vec3(0.0, 1.0, 0.0);
        }

        SurfacePoint { pos, normal, u, v }
    }

    /// Compute shaded color based on selected palette & Blinn-Phong lighting
    pub fn compute_color(&self, pt: &SurfacePoint, view_pos: Vec3) -> Color {
        let h_val = (pt.pos.y / (self.amplitude_z.max(0.1) * 1.5)).clamp(-1.0, 1.0) * 0.5 + 0.5;
        let norm_u = ((pt.u - self.u_min) / (self.u_max - self.u_min).max(0.001)).clamp(0.0, 1.0);
        let norm_v = ((pt.v - self.v_min) / (self.v_max - self.v_min).max(0.001)).clamp(0.0, 1.0);

        let base_rgb = match self.palette {
            ColorPalette::SciVisionBlue => {
                let c1 = vec3(0.05, 0.25, 0.60); // Sapphire blue
                let c2 = vec3(0.20, 0.65, 0.90); // Light cyan
                let c3 = vec3(0.85, 0.95, 1.00); // White highlight
                if h_val < 0.6 {
                    c1.lerp(c2, h_val / 0.6)
                } else {
                    c2.lerp(c3, (h_val - 0.6) / 0.4)
                }
            }
            ColorPalette::NeonCyberpunk => {
                let c1 = vec3(0.95, 0.05, 0.55); // Magenta
                let c2 = vec3(0.05, 0.85, 0.95); // Cyan
                let blend = (norm_u * 0.5 + norm_v * 0.5).clamp(0.0, 1.0);
                c1.lerp(c2, blend)
            }
            ColorPalette::Viridis => {
                let c0 = vec3(0.27, 0.00, 0.33); // Dark purple
                let c1 = vec3(0.13, 0.56, 0.55); // Teal
                let c2 = vec3(0.99, 0.90, 0.14); // Yellow
                if h_val < 0.5 {
                    c0.lerp(c1, h_val * 2.0)
                } else {
                    c1.lerp(c2, (h_val - 0.5) * 2.0)
                }
            }
            ColorPalette::GoldenObsidian => {
                let c1 = vec3(0.10, 0.08, 0.06); // Dark obsidian
                let c2 = vec3(0.85, 0.65, 0.20); // Metallic gold
                let c3 = vec3(1.00, 0.95, 0.70); // Warm gold highlight
                if h_val < 0.5 {
                    c1.lerp(c2, h_val * 2.0)
                } else {
                    c2.lerp(c3, (h_val - 0.5) * 2.0)
                }
            }
            ColorPalette::EmeraldMint => {
                let c1 = vec3(0.02, 0.25, 0.15); // Deep emerald
                let c2 = vec3(0.20, 0.80, 0.50); // Bright green
                let c3 = vec3(0.70, 0.98, 0.85); // Mint
                if h_val < 0.5 {
                    c1.lerp(c2, h_val * 2.0)
                } else {
                    c2.lerp(c3, (h_val - 0.5) * 2.0)
                }
            }
            ColorPalette::CurvatureHeatmap => {
                let diff_grad = (norm_u - norm_v).abs();
                let c1 = vec3(0.1, 0.1, 0.8);
                let c2 = vec3(0.9, 0.2, 0.1);
                c1.lerp(c2, diff_grad)
            }
            ColorPalette::WireframeOnly => vec3(0.85, 0.88, 0.92),
        };

        // Lighting calculation
        let n = pt.normal;
        let l = self.light_dir;
        let view_dir = (view_pos - pt.pos).normalize();

        let mut diff = n.dot(l).max(0.0);
        if self.double_sided && diff < 0.05 {
            diff = (-n).dot(l).max(0.0);
        }

        let h = (l + view_dir).normalize();
        let spec = if diff > 0.0 {
            n.dot(h).max(0.0).powf(self.shininess)
        } else {
            0.0
        };

        let intensity = self.ambient_light + self.diffuse_light * diff;
        let final_rgb = base_rgb * intensity + vec3(1.0, 1.0, 1.0) * (self.specular_light * spec);

        let clamped_r = final_rgb.x.clamp(0.0, 1.0);
        let clamped_g = final_rgb.y.clamp(0.0, 1.0);
        let clamped_b = final_rgb.z.clamp(0.0, 1.0);

        Color::new(clamped_r, clamped_g, clamped_b, self.opacity)
    }

    /// Build dynamic Macroquad 3D Meshes chunked in safe GPU sub-meshes
    pub fn build_meshes(&self, view_pos: Vec3) -> Vec<Mesh> {
        let nu = self.res_u.max(4);
        let nv = self.res_v.max(4);

        let du = (self.u_max - self.u_min) / (nu as f32);
        let dv = (self.v_max - self.v_min) / (nv as f32);

        let chunk_rows = 6;
        let mut meshes = Vec::new();

        let mut i_start = 0;
        while i_start < nu {
            let i_end = (i_start + chunk_rows).min(nu);
            let rows_in_chunk = i_end - i_start;

            let chunk_verts_count = (rows_in_chunk + 1) * (nv + 1);
            let mut vertices = Vec::with_capacity(chunk_verts_count);

            for i in i_start..=i_end {
                let u = self.u_min + (i as f32) * du;
                for j in 0..=nv {
                    let v = self.v_min + (j as f32) * dv;
                    let pt = self.evaluate_point(u, v);
                    let col = self.compute_color(&pt, view_pos);

                    let tex_u = i as f32 / nu as f32;
                    let tex_v = j as f32 / nv as f32;

                    let col_u8: [u8; 4] = col.into();
                    vertices.push(Vertex {
                        position: pt.pos,
                        uv: vec2(tex_u, tex_v),
                        color: col_u8,
                        normal: vec4(pt.normal.x, pt.normal.y, pt.normal.z, 0.0),
                    });
                }
            }

            let mut indices = Vec::with_capacity(rows_in_chunk * nv * 12);
            for r in 0..rows_in_chunk {
                for j in 0..nv {
                    let row1 = r * (nv + 1);
                    let row2 = (r + 1) * (nv + 1);

                    let idx0 = (row1 + j) as u16;
                    let idx1 = (row1 + j + 1) as u16;
                    let idx2 = (row2 + j) as u16;
                    let idx3 = (row2 + j + 1) as u16;

                    // Front facing triangle 1 & 2
                    indices.push(idx0);
                    indices.push(idx2);
                    indices.push(idx1);

                    indices.push(idx1);
                    indices.push(idx2);
                    indices.push(idx3);

                    if self.double_sided {
                        // Back facing triangles
                        indices.push(idx0);
                        indices.push(idx1);
                        indices.push(idx2);

                        indices.push(idx1);
                        indices.push(idx3);
                        indices.push(idx2);
                    }
                }
            }

            meshes.push(Mesh {
                vertices,
                indices,
                texture: None,
            });

            i_start = i_end;
        }

        meshes
    }

    /// Build wireframe isolines as safe GPU-accelerated 3D meshes (no raw line overflow)
    pub fn build_wireframe_meshes(&self) -> Vec<Mesh> {
        if !self.draw_wireframe {
            return Vec::new();
        }

        let mut lines = Vec::new();
        let nu = self.res_u;
        let nv = self.res_v;
        let density = self.wireframe_density.max(1);

        let step_u = ((nu / 12).max(1) * density).min(nu);
        let step_v = ((nv / 12).max(1) * density).min(nv);
        let curve_sample_step = (nu / 30).max(1);

        let du = (self.u_max - self.u_min) / (nu as f32);
        let dv = (self.v_max - self.v_min) / (nv as f32);

        // Constant U curves
        for i in (0..=nu).step_by(step_u) {
            let u = self.u_min + (i as f32) * du;
            let mut j = 0;
            while j < nv {
                let j_next = (j + curve_sample_step).min(nv);
                let v1 = self.v_min + (j as f32) * dv;
                let v2 = self.v_min + (j_next as f32) * dv;
                lines.push((self.evaluate_pos(u, v1), self.evaluate_pos(u, v2)));
                j = j_next;
            }
        }

        // Constant V curves
        for j in (0..=nv).step_by(step_v) {
            let v = self.v_min + (j as f32) * dv;
            let mut i = 0;
            while i < nu {
                let i_next = (i + curve_sample_step).min(nu);
                let u1 = self.u_min + (i as f32) * du;
                let u2 = self.u_min + (i_next as f32) * du;
                lines.push((self.evaluate_pos(u1, v), self.evaluate_pos(u2, v)));
                i = i_next;
            }
        }

        // Convert line segments into 3D ribbon quad sub-meshes
        let col_u8: [u8; 4] = self.wireframe_color.into();
        let mut meshes = Vec::new();
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let thickness = 0.012;

        for (p1, p2) in lines {
            let dir = p2 - p1;
            let len_sq = dir.length_squared();
            if len_sq < 1e-7 {
                continue;
            }
            let d = dir / len_sq.sqrt();

            let up = if d.y.abs() < 0.9 { vec3(0.0, 1.0, 0.0) } else { vec3(1.0, 0.0, 0.0) };
            let side = d.cross(up).normalize() * thickness;

            let base_idx = vertices.len() as u16;

            vertices.push(Vertex { position: p1 - side, uv: vec2(0.0, 0.0), color: col_u8, normal: vec4(0.0, 1.0, 0.0, 0.0) });
            vertices.push(Vertex { position: p1 + side, uv: vec2(1.0, 0.0), color: col_u8, normal: vec4(0.0, 1.0, 0.0, 0.0) });
            vertices.push(Vertex { position: p2 + side, uv: vec2(1.0, 1.0), color: col_u8, normal: vec4(0.0, 1.0, 0.0, 0.0) });
            vertices.push(Vertex { position: p2 - side, uv: vec2(0.0, 1.0), color: col_u8, normal: vec4(0.0, 1.0, 0.0, 0.0) });

            indices.push(base_idx);
            indices.push(base_idx + 1);
            indices.push(base_idx + 2);

            indices.push(base_idx);
            indices.push(base_idx + 2);
            indices.push(base_idx + 3);

            if indices.len() >= 3000 {
                meshes.push(Mesh {
                    vertices,
                    indices,
                    texture: None,
                });
                vertices = Vec::new();
                indices = Vec::new();
            }
        }

        if !vertices.is_empty() {
            meshes.push(Mesh {
                vertices,
                indices,
                texture: None,
            });
        }

        meshes
    }
}
