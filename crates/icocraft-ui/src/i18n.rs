#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    PtBr,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::PtBr => "PT",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::PtBr,
            Self::PtBr => Self::En,
        }
    }

    pub fn manual(self) -> &'static str {
        match self {
            Self::En => "Manual",
            Self::PtBr => "Manual",
        }
    }

    pub fn ai_agent(self) -> &'static str {
        match self {
            Self::En => "✦ AI Agent",
            Self::PtBr => "✦ Agente IA",
        }
    }

    pub fn export(self) -> &'static str {
        match self {
            Self::En => "Export",
            Self::PtBr => "Exportar",
        }
    }

    pub fn toggle_glass_tip(self) -> &'static str {
        match self {
            Self::En => "Toggle Obsidian / Light Frosted Glass",
            Self::PtBr => "Alternar Vidro Escuro / Claro",
        }
    }

    pub fn tint_name(self, idx: usize) -> &'static str {
        match (self, idx) {
            (Self::En, 0) => "Honey",
            (Self::En, 1) => "Yellow",
            (Self::En, 2) => "Emerald",
            (Self::En, _) => "Crystal",
            (Self::PtBr, 0) => "Mel",
            (Self::PtBr, 1) => "Amarelo",
            (Self::PtBr, 2) => "Verde",
            (Self::PtBr, _) => "Cristal",
        }
    }

    pub fn tool_tip(self, idx: usize) -> &'static str {
        match (self, idx) {
            (Self::En, 0) => "Select (V)",
            (Self::En, 1) => "Rectangle (R)",
            (Self::En, 2) => "Circle (O)",
            (Self::En, 3) => "Line (L)",
            (Self::En, _) => "Free Icon Catalog (Open-Source)",
            (Self::PtBr, 0) => "Selecionar (V)",
            (Self::PtBr, 1) => "Retângulo (R)",
            (Self::PtBr, 2) => "Círculo (O)",
            (Self::PtBr, 3) => "Linha (L)",
            (Self::PtBr, _) => "Catálogo Gratuito (Open-Source)",
        }
    }

    pub fn free_catalog_title(self) -> &'static str {
        match self {
            Self::En => "FREE CATALOG · MIT",
            Self::PtBr => "CATÁLOGO GRATUITO · MIT",
        }
    }

    pub fn search_hint(self) -> &'static str {
        match self {
            Self::En => "Search icon...",
            Self::PtBr => "Buscar ícone...",
        }
    }

    pub fn stroke_geometry(self) -> &'static str {
        match self {
            Self::En => "STROKE & GEOMETRY",
            Self::PtBr => "TRAÇO & GEOMETRIA",
        }
    }

    pub fn thickness(self) -> &'static str {
        match self {
            Self::En => "Width",
            Self::PtBr => "Espessura",
        }
    }

    pub fn caps(self) -> &'static str {
        match self {
            Self::En => "Caps",
            Self::PtBr => "Pontas",
        }
    }

    pub fn opacity(self) -> &'static str {
        match self {
            Self::En => "Opacity",
            Self::PtBr => "Opacidade",
        }
    }

    pub fn select_layer_hint(self) -> &'static str {
        match self {
            Self::En => "Select a layer",
            Self::PtBr => "Selecione uma camada",
        }
    }

    pub fn grid_keylines(self) -> &'static str {
        match self {
            Self::En => "GRID & KEYLINES",
            Self::PtBr => "GRADE & KEYLINES",
        }
    }

    pub fn layers_label(self) -> &'static str {
        match self {
            Self::En => "LAYERS",
            Self::PtBr => "CAMADAS",
        }
    }

    pub fn remove_layer_tip(self) -> &'static str {
        match self {
            Self::En => "Remove layer",
            Self::PtBr => "Remover camada",
        }
    }

    pub fn visibility_tip(self) -> &'static str {
        match self {
            Self::En => "Toggle visibility",
            Self::PtBr => "Visibilidade",
        }
    }

    pub fn subs_title(self) -> &'static str {
        match self {
            Self::En => "SUBSCRIPTIONS · MCP (NO API)",
            Self::PtBr => "ASSINATURAS · MCP (SEM API)",
        }
    }

    pub fn status_active(self) -> &'static str {
        match self {
            Self::En => "Active",
            Self::PtBr => "Ativo",
        }
    }

    pub fn status_pair(self) -> &'static str {
        match self {
            Self::En => "Pair",
            Self::PtBr => "Parear",
        }
    }

    pub fn status_optional(self) -> &'static str {
        match self {
            Self::En => "Optional",
            Self::PtBr => "Opcional",
        }
    }

    pub fn authorized_access(self) -> &'static str {
        match self {
            Self::En => "AUTHORIZED ACCESS",
            Self::PtBr => "ACESSO AUTORIZADO",
        }
    }

    pub fn perm_read(self) -> &'static str {
        match self {
            Self::En => "Read Project",
            Self::PtBr => "Ler Projeto",
        }
    }

    pub fn perm_edit(self) -> &'static str {
        match self {
            Self::En => "Edit 2D Canvas",
            Self::PtBr => "Editar Canvas 2D",
        }
    }

    pub fn perm_export(self) -> &'static str {
        match self {
            Self::En => "Export Files",
            Self::PtBr => "Exportar Arquivos",
        }
    }

    pub fn copy_mcp_json(self) -> &'static str {
        match self {
            Self::En => "Copy mcp.json",
            Self::PtBr => "Copiar mcp.json",
        }
    }

    pub fn copied_mcp_toast(self) -> &'static str {
        match self {
            Self::En => "mcp.json copied to clipboard",
            Self::PtBr => "mcp.json copiado para a área de transferência",
        }
    }

    pub fn mcp_activity_title(self) -> &'static str {
        match self {
            Self::En => "MCP ACTIVITY · LIVE",
            Self::PtBr => "ATIVIDADE MCP · AO VIVO",
        }
    }

    pub fn test_agent_spark(self) -> &'static str {
        match self {
            Self::En => "✦ Test Agent: Generate Spark",
            Self::PtBr => "✦ Testar Agente: Gerar Spark",
        }
    }

    pub fn take_over_manual(self) -> &'static str {
        match self {
            Self::En => "Switch to Manual →",
            Self::PtBr => "Assumir no Manual →",
        }
    }

    pub fn pixel_perfect(self, count: usize) -> String {
        match self {
            Self::En => format!("✓ Pixel-Perfect · {count} warning(s)"),
            Self::PtBr => format!("✓ Pixel-Perfect · {count} aviso(s)"),
        }
    }

    pub fn linter_issues(self, count: usize) -> String {
        match self {
            Self::En => format!("⚠ Linter: {count} issue(s)"),
            Self::PtBr => format!("⚠ Linter: {count} item(ns)"),
        }
    }

    pub fn exported_toast(self, name: &str) -> String {
        match self {
            Self::En => format!("Exported to exports/{name}.{{svg,tsx,png}}"),
            Self::PtBr => format!("Exportado em exports/{name}.{{svg,tsx,png}}"),
        }
    }

    pub fn loaded_toast(self, name: &str, lib: &str) -> String {
        match self {
            Self::En => format!("Loaded '{name}' ({lib})"),
            Self::PtBr => format!("Carregado '{name}' ({lib})"),
        }
    }

    pub fn gallery_tab(self) -> &'static str {
        match self {
            Self::En => "▶ Gallery",
            Self::PtBr => "▶ Galeria",
        }
    }

    pub fn gallery_stage_title(self) -> &'static str {
        match self {
            Self::En => "✦ SHOWCASE STAGE · PACK RECORDING",
            Self::PtBr => "✦ PALCO VITRINE · GRAVAÇÃO DE PACKS",
        }
    }

    pub fn gallery_rec(self) -> &'static str {
        match self {
            Self::En => "● Record",
            Self::PtBr => "● Gravar",
        }
    }

    pub fn gallery_stop_rec(self) -> &'static str {
        match self {
            Self::En => "■ Recording",
            Self::PtBr => "■ Gravando",
        }
    }

    pub fn gallery_carousel(self) -> &'static str {
        match self {
            Self::En => "Carousel",
            Self::PtBr => "Carrossel",
        }
    }

    pub fn gallery_grid(self) -> &'static str {
        match self {
            Self::En => "Live Grid",
            Self::PtBr => "Grade Viva",
        }
    }

    pub fn gallery_edit_manual(self) -> &'static str {
        match self {
            Self::En => "Edit in Manual",
            Self::PtBr => "Editar no Manual",
        }
    }

    pub fn gallery_export_pack(self) -> &'static str {
        match self {
            Self::En => "Export Pack PNGs",
            Self::PtBr => "Exportar PNGs",
        }
    }

    pub fn gallery_exported_toast(self, count: usize) -> String {
        match self {
            Self::En => format!("Exported {count} showcase PNGs to exports/gallery_showcase/"),
            Self::PtBr => format!("Exportados {count} PNGs em exports/gallery_showcase/"),
        }
    }
}
