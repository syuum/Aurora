use crate::device::GpuDevice;
use crate::error::Result;
// クレートルート (lib.rs) から直接インポートするように修正します
use crate::DrawCommand;

pub struct Batch {
    commands: Vec<DrawCommand>,
}

impl Batch {
    pub fn new(commands: Vec<DrawCommand>) -> Self {
        Self { commands }
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }
}

pub struct BatchBuilder<'a> {
    device: &'a GpuDevice,
    commands: Vec<DrawCommand>,
}

impl<'a> BatchBuilder<'a> {
    pub fn new(device: &'a GpuDevice) -> Self {
        Self {
            device,
            commands: Vec::new(),
        }
    }

    pub fn add_command(mut self, command: DrawCommand) -> Self {
        self.commands.push(command);
        self
    }

    pub async fn build_from_commands(mut self, commands: Vec<DrawCommand>) -> Result<Batch> {
        self.commands.extend(commands);
        Ok(Batch::new(self.commands))
    }

    pub fn build(self) -> Batch {
        Batch::new(self.commands)
    }
}