use crate::Block;
use aurora_core::error::Result;
use pulldown_cmark::{Parser, Event, Tag};

pub struct Document {
    pub blocks: Vec<Block>,
}

impl Document {
    pub fn parse(content: &str) -> Result<Self> {
        let parser = Parser::new(content);
        let mut blocks = Vec::new();
        let mut current_block: Option<BlockBuilder> = None;

        for event in parser {
            match event {
                // 構造体パターンのため、`level` を取り出し他は `..` で省略します
                Event::Start(Tag::Heading { level, .. }) => {
                    if let Some(BlockBuilder::Heading { mut content, level: _ }) = current_block.take() {
                        blocks.push(Block::Heading {
                            level: 1,
                            content,
                        });
                    }
                    current_block = Some(BlockBuilder::Heading {
                        level: level as u8,
                        content: String::new(),
                    });
                }
                Event::Start(Tag::Paragraph) => {
                    current_block = Some(BlockBuilder::Paragraph(String::new()));
                }
                Event::Start(Tag::CodeBlock(_)) => {
                    current_block = Some(BlockBuilder::CodeBlock {
                        lang: String::new(),
                        code: String::new(),
                    });
                }
                Event::Text(text) => {
                    if let Some(ref mut builder) = current_block {
                        match builder {
                            BlockBuilder::Heading { content, .. }
                            | BlockBuilder::Paragraph(content) => {
                                content.push_str(&text);
                            }
                            BlockBuilder::CodeBlock { code, .. } => {
                                code.push_str(&text);
                            }
                            _ => {}
                        }
                    }
                }
                Event::End(_) => {
                    if let Some(builder) = current_block.take() {
                        if let Some(block) = builder.finish() {
                            blocks.push(block);
                        }
                    }
                }
                Event::HardBreak | Event::SoftBreak => {
                    if let Some(ref mut builder) = current_block {
                        match builder {
                            BlockBuilder::Paragraph(content) => content.push('\n'),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        if let Some(builder) = current_block.take() {
            if let Some(block) = builder.finish() {
                blocks.push(block);
            }
        }

        Ok(Self { blocks })
    }
}

enum BlockBuilder {
    Heading { level: u8, content: String },
    Paragraph(String),
    CodeBlock { lang: String, code: String },
}

impl BlockBuilder {
    fn finish(self) -> Option<Block> {
        match self {
            BlockBuilder::Heading { level, content } => {
                Some(Block::Heading { level, content })
            }
            BlockBuilder::Paragraph(content) => {
                if content.is_empty() {
                    None
                } else {
                    Some(Block::Paragraph(content))
                }
            }
            BlockBuilder::CodeBlock { lang, code } => {
                Some(Block::CodeBlock { lang, code })
            }
        }
    }
}