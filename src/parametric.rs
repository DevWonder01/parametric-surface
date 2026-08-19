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
            res_u: 100,
            res_v: 100,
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
    /// Compute 3D position r(u,v)
    pub fn evaluate_pos(&self, u: f32, v: f32) -> Vec3 {
        let x = v * (u / self.param_a).cos();
        let y = u * (v / self.param_b).cos();
        let z = self.amplitude_z * (self.freq_c * (u * u - v * v)).sin();
        vec3(x, z, y) // Mapping z to Y-up in 3D world space for intuitive viewing
    }

    /// Analytical partial derivatives and normal vector
    pub fn evaluate_point(&self, u: f32, v: f32) -> SurfacePoint {
        let pos = self.evaluate_pos(u, v);

        // Analytical derivatives
        // x = v * cos(u/a) => dx/du = -v/a * sin(u/a), dx/dv = cos(u/a)
        // y = u * cos(v/b) => dy/du = cos(v/b), dy/dv = -u/b * sin(v/b)
        // z = A * sin(c*(u^2 - v^2)) => dz/du = A*c*2u * cos(c*(u^2-v^2)), dz/dv = -A*c*2v * cos(c*(u^2-v^2))
        let sin_u_a = (u / self.param_a).sin();
        let cos_u_a = (u / self.param_a).cos();
        let sin_v_b = (v / self.param_b).sin();
        let cos_v_b = (v / self.param_b).cos();
        let cos_z_arg = (self.freq_c * (u * u - v * v)).cos();

        let dx_du = - (v / self.param_a) * sin_u_a;
        let dx_dv = cos_u_a;

        let dy_du = cos_v_b;
        let dy_dv = - (u / self.param_b) * sin_v_b;

        let dz_du = self.amplitude_z * self.freq_c * 2.0 * u * cos_z_arg;
        let dz_dv = - self.amplitude_z * self.freq_c * 2.0 * v * cos_z_arg;

        // In 3D space: X = x, Y = z, Z = y
        let tu = vec3(dx_du, dz_du, dy_du);
        let tv = vec3(dx_dv, dz_dv, dy_dv);

        let mut normal = tu.cross(tv);
        if normal.length_squared() > 1e-6 {
            normal = normal.normalize();
        } else {
            normal = vec3(0.0, 1.0, 0.0);
        }

        SurfacePoint { pos, normal, u, v }
    }

    /// Color evaluation based on palette, lighting, normal and parameters
    pub fn compute_color(&self, pt: &SurfacePoint, view_pos: Vec3) -> Color {
        // Base color from palette
        let base_rgb = match self.palette {
            ColorPalette::SciVisionBlue => {
                // Classic blue watercolor aesthetic: light azure center, deep sapphire outer folds
                let height_factor = (pt.pos.y / (self.amplitude_z.max(0.1)) + 1.0) * 0.5;
                let height_factor = height_factor.clamp(0.0, 1.0);
                
                let dist_from_center = (pt.u * pt.u + pt.v * pt.v).sqrt() / 7.07; // max dist ~ sqrt(50)
                let t = (height_factor * 0.5 + dist_from_center * 0.5).clamp(0.0, 1.0);
                
                // Color ramp: Cyan Blue -> Royal Blue -> Deep Indigo
                let r = lerp(0.2, 0.05, t);
                let g = lerp(0.55, 0.25, t);
                let b = lerp(0.95, 0.75, t);
                vec3(r, g, b)
            }
            ColorPalette::NeonCyberpunk => {
                let t = ((pt.u + pt.v) / 10.0 + 0.5).clamp(0.0, 1.0);
                let r = (t * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                let g = ((t + 0.33) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                let b = ((t + 0.66) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                vec3(r, g * 0.7 + 0.3, b)
            }
            ColorPalette::Viridis => {
                let height_norm = (pt.pos.y / (self.amplitude_z.max(0.1)) + 1.0) * 0.5;
                let t = height_norm.clamp(0.0, 1.0);
                // Viridis approx ramp
                let r = (0.280 + 0.70 * t - 0.2 * t * t).clamp(0.0, 1.0);
                let g = (0.165 + 1.25 * t - 0.65 * t * t).clamp(0.0, 1.0);
                let b = (0.476 - 0.35 * t + 0.10 * t * t).clamp(0.0, 1.0);
                vec3(r, g, b)
            }
            ColorPalette::GoldenObsidian => {
                let n_dot_up = (pt.normal.y.abs()).clamp(0.0, 1.0);
                let r = lerp(0.1, 0.95, n_dot_up);
                let g = lerp(0.08, 0.75, n_dot_up);
                let b = lerp(0.12, 0.30, n_dot_up);
                vec3(r, g, b)
            }
            ColorPalette::EmeraldMint => {
                let t = (pt.u.sin() * pt.v.cos() * 0.5 + 0.5).clamp(0.0, 1.0);
                let r = lerp(0.05, 0.3, t);
                let g = lerp(0.5, 0.95, t);
                let b = lerp(0.3, 0.7, t);
                vec3(r, g, b)
            }
            ColorPalette::CurvatureHeatmap => {
                // Highlighting variation rate
                let curvature_approx = (pt.u.abs() + pt.v.abs()) / 10.0;
                let t = curvature_approx.clamp(0.0, 1.0);
                vec3(t, 1.0 - t, 0.5 * (1.0 - (t - 0.5).abs()))
            }
            ColorPalette::WireframeOnly => {
                vec3(0.9, 0.92, 0.95)
            }
        };

        // Lighting model (Blinn-Phong)
        let mut n = pt.normal;
        let view_dir = (view_pos - pt.pos).normalize();
        
        // Double-sided lighting
        if self.double_sided && n.dot(view_dir) < 0.0 {
            n = -n;
        }

        let l = self.light_dir;
        let diff = n.dot(l).max(0.0);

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

    /// Build dynamic Macroquad 3D Mesh
    pub fn build_mesh(&self, view_pos: Vec3) -> Mesh {
        let nu = self.res_u.max(4);
        let nv = self.res_v.max(4);

        let total_verts = (nu + 1) * (nv + 1);
        let mut vertices = Vec::with_capacity(total_verts);

        let du = (self.u_max - self.u_min) / (nu as f32);
        let dv = (self.v_max - self.v_min) / (nv as f32);

        // Generate Vertices
        for i in 0..=nu {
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

        // Generate Indices
        let total_indices = nu * nv * 6;
        let mut indices = Vec::with_capacity(total_indices);

        for i in 0..nu {
            for j in 0..nv {
                let row1 = i * (nv + 1);
                let row2 = (i + 1) * (nv + 1);

                let idx0 = (row1 + j) as u16;
                let idx1 = (row1 + j + 1) as u16;
                let idx2 = (row2 + j) as u16;
                let idx3 = (row2 + j + 1) as u16;

                // Triangle 1
                indices.push(idx0);
                indices.push(idx2);
                indices.push(idx1);

                // Triangle 2
                indices.push(idx1);
                indices.push(idx2);
                indices.push(idx3);

                if self.double_sided {
                    // Reverse winding for double sided
                    indices.push(idx0);
                    indices.push(idx1);
                    indices.push(idx2);

                    indices.push(idx1);
                    indices.push(idx3);
                    indices.push(idx2);
                }
            }
        }

        Mesh {
            vertices,
            indices,
            texture: None,
        }
    }

    /// Extract Isolines for crisp parametric grid visualization
    pub fn generate_isolines(&self) -> Vec<(Vec3, Vec3)> {
        if !self.draw_wireframe {
            return Vec::new();
        }

        let mut lines = Vec::new();
        let nu = self.res_u;
        let nv = self.res_v;
        let step_u = self.wireframe_density.max(1);
        let step_v = self.wireframe_density.max(1);

        let du = (self.u_max - self.u_min) / (nu as f32);
        let dv = (self.v_max - self.v_min) / (nv as f32);

        // Constant U curves (varying V)
        for i in (0..=nu).step_by(step_u) {
            let u = self.u_min + (i as f32) * du;
            for j in 0..nv {
                let v1 = self.v_min + (j as f32) * dv;
                let v2 = self.v_min + ((j + 1) as f32) * dv;
                let p1 = self.evaluate_pos(u, v1);
                let p2 = self.evaluate_pos(u, v2);
                lines.push((p1, p2));
            }
        }

        // Constant V curves (varying U)
        for j in (0..=nv).step_by(step_v) {
            let v = self.v_min + (j as f32) * dv;
            for i in 0..nu {
                let u1 = self.u_min + (i as f32) * du;
                let u2 = self.u_min + ((i + 1) as f32) * du;
                let p1 = self.evaluate_pos(u1, v);
                let p2 = self.evaluate_pos(u2, v);
                lines.push((p1, p2));
            }
        }

        lines
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
