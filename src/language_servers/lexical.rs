use zed_extension_api::{
    self as zed, CodeLabel, CodeLabelSpan, LanguageServerId, Result, Worktree,
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    serde_json::Value,
};

use crate::language_servers::{config, util};

struct LexicalBinary {
    path: String,
    args: Vec<String>,
}

pub struct Lexical;

impl Lexical {
    pub const LANGUAGE_SERVER_ID: &'static str = "lexical";
    const DISABLE_NOTICE: &'static str = "\n\nThe Elixir extension will no longer install Lexical for you.\n\
    Support for it will be removed some time in the future; the\n\
    lexical-lsp/lexical repository was archived on **2025-08-30**.\n\n\
    Consider switching to Expert or Dexter instead.\n\n\
    If you would still like to use Lexical for now, provide your\n\
    own custom `lexical` binary by passing its path in your settings\n\
    file via `lsp.lexical.binary.path`.";

    pub fn new() -> Self {
        Self
    }

    pub fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let lexical = self.language_server_binary(language_server_id, worktree)?;

        Ok(zed::Command {
            command: lexical.path,
            args: lexical.args,
            env: Default::default(),
        })
    }

    fn language_server_binary(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<LexicalBinary> {
        let (platform, _arch) = zed::current_platform();
        if platform == zed::Os::Windows {
            return Err(format!("unsupported platform: {platform:?}"));
        }

        util::remove_outdated_versions(Self::LANGUAGE_SERVER_ID, Self::LANGUAGE_SERVER_ID)?;

        let binary_settings = config::get_binary_settings(Self::LANGUAGE_SERVER_ID, worktree);
        let binary_args = config::get_binary_args(&binary_settings).unwrap_or_default();

        if let Some(binary_path) = config::get_binary_path(&binary_settings) {
            return Ok(LexicalBinary {
                path: binary_path,
                args: binary_args,
            });
        }

        if let Some(binary_path) = worktree.which(Self::LANGUAGE_SERVER_ID) {
            return Ok(LexicalBinary {
                path: binary_path,
                args: binary_args,
            });
        }

        Err(Self::DISABLE_NOTICE.to_string())
    }

    pub fn language_server_initialization_options(
        &mut self,
        _worktree: &Worktree,
    ) -> Result<Option<Value>> {
        Ok(None)
    }

    pub fn language_server_workspace_configuration(
        &mut self,
        _worktree: &Worktree,
    ) -> Result<Option<Value>> {
        Ok(None)
    }

    pub fn label_for_completion(&self, completion: Completion) -> Option<CodeLabel> {
        match completion.kind? {
            CompletionKind::Module
            | CompletionKind::Class
            | CompletionKind::Interface
            | CompletionKind::Struct => {
                let name = completion.label;
                let defmodule = "defmodule ";
                let code = format!("{defmodule}{name}");

                Some(CodeLabel {
                    code,
                    spans: vec![CodeLabelSpan::code_range(
                        defmodule.len()..defmodule.len() + name.len(),
                    )],
                    filter_range: (0..name.len()).into(),
                })
            }
            CompletionKind::Function | CompletionKind::Constant => {
                let name = completion.label;
                let def = "def ";
                let code = format!("{def}{name}");

                Some(CodeLabel {
                    code,
                    spans: vec![CodeLabelSpan::code_range(def.len()..def.len() + name.len())],
                    filter_range: (0..name.len()).into(),
                })
            }
            CompletionKind::Operator => {
                let name = completion.label;
                let def_a = "def a ";
                let code = format!("{def_a}{name} b");

                Some(CodeLabel {
                    code,
                    spans: vec![CodeLabelSpan::code_range(
                        def_a.len()..def_a.len() + name.len(),
                    )],
                    filter_range: (0..name.len()).into(),
                })
            }
            _ => None,
        }
    }

    pub fn label_for_symbol(&self, symbol: Symbol) -> Option<CodeLabel> {
        let name = &symbol.name;

        let (code, filter_range, display_range) = match symbol.kind {
            SymbolKind::Module | SymbolKind::Class | SymbolKind::Interface | SymbolKind::Struct => {
                let defmodule = "defmodule ";
                let code = format!("{defmodule}{name}");
                let filter_range = 0..name.len();
                let display_range = defmodule.len()..defmodule.len() + name.len();
                (code, filter_range, display_range)
            }
            SymbolKind::Function => {
                let def = "def ";
                let code = format!("{def}{name}");
                let filter_range = 0..name.len();
                let display_range = def.len()..def.len() + name.len();
                (code, filter_range, display_range)
            }
            SymbolKind::Constant => {
                let code = name.clone();
                let filter_range = 0..code.len();
                let display_range = 0..code.len();
                (code, filter_range, display_range)
            }
            _ => return None,
        };

        Some(CodeLabel {
            spans: vec![CodeLabelSpan::code_range(display_range)],
            filter_range: filter_range.into(),
            code,
        })
    }
}
