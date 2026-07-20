use crate::error::Result;

pub struct Shader {
    code: String,
    entry_point: String,
}

impl Shader {
    pub fn new(code: String, entry_point: String) -> Self {
        Self { code, entry_point }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn entry_point(&self) -> &str {
        &self.entry_point
    }
}

pub struct ShaderCompiler;

impl ShaderCompiler {
    pub fn compile_wgsl(source: &str) -> Result<Shader> {
        // In production, would use naga or similar for validation
        Ok(Shader::new(source.to_string(), "main".to_string()))
    }

    pub fn default_vertex_shader() -> Shader {
        Shader::new(
            r#"
@vertex
fn main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    let vertices = array(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(0.0, 1.0),
    );
    return vec4<f32>(vertices[vertex_index], 0.0, 1.0);
}
            "#
            .to_string(),
            "main".to_string(),
        )
    }

    pub fn default_fragment_shader() -> Shader {
        Shader::new(
            r#"
@fragment
fn main() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
            "#
            .to_string(),
            "main".to_string(),
        )
    }
}
