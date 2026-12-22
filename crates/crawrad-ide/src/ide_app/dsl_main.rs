//! THE MAIN DSL of the IDE — the visual tree of windows, bars, docks, and dialogs (ADR 0043).

use makepad_code_editor::*;
use makepad_widgets::*;

live_design! {
link crawrad_dsl_main;
use link::widgets::*;
use link::theme::*;
use link::crawrad_theme::*;
use link::crawrad_dialogs::*;
use link::crawrad_minimap::*;
use link::crawrad_panels::*;
use link::crawrad::*;
use makepad_code_editor::form_check_view::*;
use makepad_code_editor::release_size_view::*;
use makepad_code_editor::environment_view::*;
use makepad_code_editor::tests_panel_view::*;
use makepad_code_editor::data_tree_view::DataTreeView;
use makepad_code_editor::data_grid_view::DataGridPanelBody;
use makepad_code_editor::output_view::*;
use makepad_code_editor::source_control_view::SourceControlView;
use makepad_code_editor::code_view::CodeView;

pub CrawradMainUi = <Window> {
        window: { inner_size: vec2(1440.0, 900.0), title: "CrawRAD Studio" },
        pass: { clear_color: (CRAWRAD_GROUND) },
        body = <CrawradGround> {
            // The body is Flow::Overlay so that children with abs_pos retain their geometry.
            flow: Overlay,
            width: Fill, height: Fill,

            // The IDE COLUMN: bar, workspace, and footer.
            content = <View> {
                flow: Down,
                width: Fill, height: Fill,

                // --- 1. TOP TITLEBAR & MENU BAR ---
                // Menu titles and Codicon icons are populated at runtime by montar_cromo.
                top_titlebar = <CrawradBand> {
                    width: Fill, height: (CRAWRAD_BARRA_ALTURA),
                    flow: Right, align: { y: 0.5 },
                    padding: { left: (CRAWRAD_ESPACO_S), right: (CRAWRAD_CARD_GAP) },
                    spacing: 0.0,

                    // The app's own icon before the menus, as other IDEs do (owner, 13/11).
                    app_icon = <Image> { width: 24.0, height: 24.0, margin: { left: 2.0, right: (CRAWRAD_ESPACO_S) } }
                    menu_file = <CrawradMenuButton> { text: "" }
                    menu_edit = <CrawradMenuButton> { text: "" }
                    menu_view = <CrawradMenuButton> { text: "" }
                    menu_go = <CrawradMenuButton> { text: "" }
                    menu_refactor = <CrawradMenuButton> { text: "" }
                    menu_project = <CrawradMenuButton> { text: "" }
                    menu_run = <CrawradMenuButton> { text: "" }
                    menu_terminal = <CrawradMenuButton> { text: "" }
                    menu_component = <CrawradMenuButton> { text: "" }
                    menu_tools = <CrawradMenuButton> { text: "" }
                    menu_help = <CrawradMenuButton> { text: "" }

                    sep_menu = <CrawradBarSeparator> {}
                    btn_undo = <CrawradDrawnIconButton> { }
                    btn_redo = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) }, }
                    btn_save = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) }, }
                    btn_save_all = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) }, }
                    btn_preview = <View> {
                        width: (CRAWRAD_ALVO_ICONE), height: (CRAWRAD_ALVO_ICONE),
                        flow: Overlay,
                        margin: { left: (CRAWRAD_ESPACO_XS) }
                        button = <CrawradSplitButton> {
                            width: (CRAWRAD_ALVO_ICONE), padding: 0., margin: 0., text: "",
                            draw_bg: { color: (CRAWRAD_CONTROLE), color_hover: (CRAWRAD_BORDA_CONTROLE), color_down: (CRAWRAD_SELECAO_FORTE) }
                        }
                        icone = <CrawradIconFace> {
                            glyph = { draw_bg: { color: (CRAWRAD_TEXTO_PRIMARIO) } }
                        }
                    }
                    btn_preview_menu = <View> {
                        width: 18.0, height: (CRAWRAD_ALVO_ICONE),
                        flow: Overlay,
                        button = <CrawradSplitButton> {
                            width: 18.0, padding: 0., margin: 0., text: "",
                            draw_bg: { radius_left: 0.0, radius_right: (CRAWRAD_RAIO_BOTAO), color: (CRAWRAD_CONTROLE), color_hover: (CRAWRAD_BORDA_CONTROLE), color_down: (CRAWRAD_SELECAO_FORTE) }
                        }
                        icone = <CrawradIconFace> {
                            glyph = {
                                width: (CRAWRAD_FONTE_PEQUENO), height: (CRAWRAD_FONTE_PEQUENO),
                                draw_bg: { color: (CRAWRAD_TEXTO_PRIMARIO) }
                            }
                        }
                    }
                    btn_build = <CrawradCaptionButton> { margin: { left: (CRAWRAD_GRUPO_BARRA) } }
                    btn_play = <CrawradCaptionButton> {
                        margin: { left: (CRAWRAD_ESPACO_S) }
                        button = <CrawradSplitButton> {
                            padding: {
                                left: (9.0 + CRAWRAD_ICONE_GRADE + 6.0),
                                right: 12., top: 0., bottom: 0.
                            }
                        }
                        icon_slot = { glyph = { draw_bg: { color: (CRAWRAD_GROUND) } } }
                    }
                    btn_play_menu = <View> {
                        width: 22.0, height: (CRAWRAD_ALVO_ICONE),
                        flow: Overlay,
                        button = <CrawradSplitButton> {
                            width: 22.0, padding: 0., text: "",
                            draw_bg: {
                                radius_left: 0.0, radius_right: (CRAWRAD_RAIO_BOTAO)
                                color: (CRAWRAD_BOTAO_PRIMARIO_DOWN), color_hover: (CRAWRAD_BOTAO_PRIMARIO)
                            }
                        }
                        icone = <CrawradIconFace> {
                            glyph = {
                                width: (CRAWRAD_FONTE_PEQUENO), height: (CRAWRAD_FONTE_PEQUENO),
                                draw_bg: { color: (CRAWRAD_GROUND) }
                            }
                        }
                    }
                    // A picker, not a command: neutral, beside the orange Run.
                    btn_run_on = <CrawradButton> {
                        width: Fit, height: (CRAWRAD_ALVO_ICONE),
                        margin: { left: (CRAWRAD_ESPACO_S) },
                        padding: { left: 10., right: 10., top: 0., bottom: 0. },
                        visible: false,
                        text: ""
                    }
                    sep_debug = <CrawradBarSeparator> {}
                    tb_debug_pause = <CrawradDebugBarButton> { margin: 0. }
                    tb_debug_stop = <CrawradDebugBarButton> {
                        icone = { glyph = { draw_bg: { color: (CRAWRAD_ERRO) } } }
                    }
                    tb_step_over = <CrawradDebugBarButton> {}
                    tb_step_into = <CrawradDebugBarButton> {}
                    tb_step_out = <CrawradDebugBarButton> {}

                    // Centered project title
                    title_container = <View> {
                        width: Fill, height: Fill,
                        align: { x: 0.5, y: 0.5 },
                        title_lbl = <CrawradLabel> {
                            draw_text: { color: (CRAWRAD_TEXTO_TERCIARIO) },
                            text: ""
                        }
                    }

                    btn_min = <CrawradMinButton> {}
                    btn_max = <CrawradMaxButton> {}
                    btn_restore = <CrawradRestoreButton> {}
                    btn_close = <CrawradCloseButton> {}
                }

                // --- 2. MAIN HORIZONTAL WORKSPACE ---
                main_workspace = <View> {
                    width: Fill, height: Fill,
                    flow: Right,
                    show_bg: true,
                    draw_bg: { color: (CRAWRAD_GROUND) },
                    padding: { top: 0.0, bottom: 0.0, left: 0.0, right: (CRAWRAD_CARD_GAP) },

                    activity_rail = <CrawradCardRail> {
                            width: (CRAWRAD_RAIL_LARGURA), height: Fill,
                            flow: Down,

                            rail_list = <PortalList> {
                                width: Fill, height: Fill,
                                // The rail scrollbar has zero width: the rail has
                                // fixed destinations and does not scroll.
                                scroll_bar: <CrawradScrollBar> { bar_size: 0.0 }

                                // The TEMPLATE of a destination: see `rail.rs`.
                                // A rail destination DRAWS its icon (#194):
                                // button underneath, drawing over it.
                                // The layer underneath, and the one size in
                                // the IDE that is meant to stand out. The
                                // drawing itself is the frame's, declared
                                // after the button: replacing a field keeps
                                // its place in the painting order.
                                Destino = <CrawradDrawnOver> {
                                    width: Fit, height: Fit,
                                    button = <CrawradRailButton> { text: "" }
                                    icone = {
                                        glyph = {
                                            width: (CRAWRAD_ICONE_TRILHO),
                                            height: (CRAWRAD_ICONE_TRILHO)
                                        }
                                    }
                                }
                            }

                            // The gear DRAWS itself (#181): a button with the
                            // chrome icon laid over it, which is the shape a
                            // captioned toolbar button already had. A Button
                            // cannot hold a child, and a texture can only be
                            // bound on a View, so the icon is a sibling in an
                            // overlay rather than the button's own text.
                            rail_settings = <View> {
                                width: Fit, height: Fit,
                                flow: Overlay,
                                // No margin beside it, or the gear sits
                                // off-centre and clipped while every icon
                                // above it is centred in the column.
                                margin: { left: 0.0, right: 0.0, top: 4.0, bottom: 6.0 },
                                button = <CrawradRailButtonMuted> {
                                    margin: 0.0,
                                    text: ""
                                }
                                // The gear lives IN the rail, so it is the
                                // rail's size: at the ordinary one it sat
                                // smaller than every icon above it.
                                icone = <CrawradIconFace> {
                                    glyph = {
                                        width: (CRAWRAD_ICONE_TRILHO),
                                        height: (CRAWRAD_ICONE_TRILHO)
                                    }
                                }
                            }
                        }

                        // The options bar and left panel are joined
                        // without an internal divider (modern-editor style, ADR 0014 / Amendment 10).
                        sep_rail = <View> {
                            width: 0.0, height: 0.0,
                            visible: false
                        }

                        dock = <CrawradDock> {
                            width: Fill, height: Fill,

                            // ------------------------------------------ the templates

                            PanelComponents = <CrawradPanelComponents> {}
                            PanelInspector = <CrawradPanelInspector> {}
                            // The EXPLORER: who owns each file (ADR 0016).
                            // Line count comes from the generator plan (ADR 0027).
                            PanelExplorer = <CrawradPanelExplorer> {}
                            // The PACKAGE MANAGER: crates.io store (ADR 0014, Amendment 8).
                            PanelPackages = <CrawradPanelPackages> {}
                            // RUN AND DEBUG: the controls docked on
                            // top, the sections below — `crawrad_host::debug_panel`.
                            PanelDebug = <CrawradPanelDebug> {}
                            // FIND ALL REFERENCES: `crawrad_host::references`.
                            PanelReferences = <CrawradPanelReferences> {}
                            PanelProblems = <CrawradPanelProblems> {}
                            // EXTENSION VIEWS: `crawrad_extension_host::views`.
                            PanelExtensions = <CrawradPanelExtensions> {}
                            PanelNotes = <CrawradPanelNotes> {}
                            // SOURCE CONTROL: `crawrad_host::source_control`.
                            PanelSourcecontrol = <CrawradPanelLeft> {
                                width: Fill, height: Fill,
                                flow: Down,
                                sc_header = <CrawradPanelHeader> {
                                    title = { text: "Source Control" }
                                    sc_spacer = <CrawradFiller> {}
                                    btn_panel_close = <CrawradDrawnPanelClose> {}
                                }
                                sc_view = <SourceControlView> {}
                            }
                            PanelTests = <CrawradPanelLeft> {
                                tests_view = <TestsPanelView> {}
                            }
                            PanelData = <CrawradPanelLeft> {
                                data_tree = <DataTreeView> {}
                            }
                            PanelData_grid = <CrawradPanel> {
                                data_body = <DataGridPanelBody> {}
                            }
                            PanelTestoutput = <CrawradPanel> {
                                flow: Down,
                                to_header = <CrawradAreaHeader> {}
                                output_view = <TestOutputView> {}
                            }
                            PanelOutput = <CrawradPanel> {
                                flow: Down,
                                out_header = <CrawradAreaHeader> {}
                                out_view = <OutputView> {}
                            }
                            PanelDevicelog = <CrawradPanel> {
                                flow: Down,
                                dl_header = <CrawradAreaHeader> {}
                                dl_view = <OutputView> {}
                            }
                            PanelFormcheck = <CrawradPanel> {
                                flow: Down,
                                fc_header = <CrawradAreaHeader> {}
                                check_view = <FormCheckView> {}
                            }
                            PanelDesign = <CrawradPanelDesign> {}
                            PanelChat = <CrawradPanelChat> {}
                            PanelTerminal = <CrawradPanelTerminal> {}
                            root = Splitter {
                                axis: Horizontal,
                                align: FromA((CRAWRAD_DOCA_LARGURA)),
                                a: dock_left,
                                b: dock_rest
                            }
                            dock_rest = Splitter {
                                axis: Horizontal,
                                align: FromB((CRAWRAD_CHAT_LARGURA)),
                                a: dock_center,
                                b: dock_right
                            }
                            dock_left = Tabs { tabs: [tab_components], selected: 0, closable: true }
                            dock_center = Tabs { tabs: [tab_design], selected: 0, closable: true }
                            dock_right = Tabs { tabs: [tab_chat], selected: 0, closable: true }
                            tab_components = Tab { name: "", template: PermanentTab, kind: PanelComponents }
                            tab_design = Tab { name: "", template: PermanentTab, kind: PanelDesign }
                            tab_chat = Tab { name: "", template: PermanentTab, kind: PanelChat }
                            tab_terminal = Tab { name: "", template: PermanentTab, kind: PanelTerminal }
                        }
                    }

                // --- 3. BOTTOM STATUS BAR ---
                bottom_status_bar = <CrawradStatusBar> {
                    width: Fill, height: (CRAWRAD_RODAPE_ALTURA),
                    flow: Right, align: { y: 0.5 },

                    cell_target = <CrawradStatusCell> {
                        ic_target = <CrawradDrawnStatusIcon> {}
                        lbl_target = <CrawradStatusText> { text: "" }
                    }
                    cell_project = <CrawradStatusCell> {
                        lbl_project = <CrawradStatusText> { text: "" }
                    }
                    cell_problems = <CrawradStatusCell> {
                        ic_errors = <CrawradDrawnStatusIcon> {
                            draw_bg: { color: (CRAWRAD_ERRO) }
                        }
                        lbl_errors = <CrawradStatusText> { text: "" }
                        ic_warnings = <CrawradDrawnStatusIcon> {
                            margin: { left: (CRAWRAD_ESPACO_S) },
                            draw_bg: { color: (CRAWRAD_AVISO) }
                        }
                        lbl_warnings = <CrawradStatusText> { text: "" }
                    }
                    // Hidden until a server is asked for: no Rust file open, nothing to say.
                    cell_lsp = <CrawradStatusCell> { visible: false, cursor: Hand, lsp_icon = <CrawradLspIcon> {}, lbl_lsp = <CrawradStatusText> { text: "" } }
                    cell_lsp_progress = <CrawradStatusCell> { visible: false, width: 230.0, lbl_lsp_progress = <CrawradStatusText> { width: Fill, draw_text: { color: (CRAWRAD_TEXTO_TERCIARIO) }, text: "" } }

                    cell_message = <CrawradStatusCell> {
                        width: Fill,
                        opened_file_label = <CrawradStatusText> { text: "" }
                    }

                    cell_selection = <CrawradStatusCell> {
                        // Hidden: the Object Inspector header names the selection (MCP still reads it).
                        visible: false,
                        status_nodes_label = <CrawradStatusText> { text: "" }
                    }
                    cell_nodes = <CrawradStatusCell> {
                        lbl_nodes = <CrawradStatusText> { text: "" }
                    }
                    cell_rev = <CrawradStatusCell> {
                        lbl_rev = <CrawradStatusText> { text: "" }
                    }
                    cell_zoom = <CrawradStatusCell> {
                        ic_zoom = <CrawradDrawnStatusIcon> {}
                        lbl_zoom = <CrawradStatusText> { text: "" }
                    }
                    // The framework's credit keeps its accent pill: moved down, not dimmed.
                    cell_framework = <CrawradStatusCell> {
                        pill = <View> {
                            width: Fit, height: 16.0, align: { y: 0.5 }, show_bg: true,
                            padding: { left: (CRAWRAD_ESPACO_M), right: (CRAWRAD_ESPACO_M) },
                            draw_bg: { color: (CRAWRAD_SELECAO) },
                            lbl_framework = <CrawradStatusText> { draw_text: { color: (CRAWRAD_ACENTO_TEXTO) }, text: "" }
                        }
                    }
                }

            }

            menu_popup = <CrawradMenuPopup> {}
            // The submenu beside it: the same panel, its own list.
            menu_sub_popup = <CrawradMenuPopup> {}


            align_pad = <CrawradInspectorPad> {
                visible: false,
                abs_pos: vec2(0.0, 0.0),

                align_paper = <CrawradAlignPaper> {
                    zone_top = <CrawradAlignZone> {
                        width: Fill, height: (CRAWRAD_ALIGN_FAIXA)
                    }
                    align_middle = <View> {
                        width: Fill, height: Fill,
                        flow: Right,
                        spacing: (CRAWRAD_ESPACO_XS)
                        zone_left = <CrawradAlignZone> {
                            width: (CRAWRAD_ALIGN_FAIXA), height: Fill
                        }
                        zone_client = <CrawradAlignZone> {
                            width: Fill, height: Fill
                        }
                        zone_right = <CrawradAlignZone> {
                            width: (CRAWRAD_ALIGN_FAIXA), height: Fill
                        }
                    }
                    zone_bottom = <CrawradAlignZone> {
                        width: Fill, height: (CRAWRAD_ALIGN_FAIXA)
                    }
                }
                zone_none = <CrawradButton> { width: Fill, text: "" }
            }

            items_dialog = <CrawradItemsDialog> {}
            lines_dialog = <CrawradLinesDialog> {}
            // RENAME SYMBOL: the new name, then the preview.
            rename_dialog = <CrawradRenameDialog> {}
            name_dialog = <CrawradRenameDialog> {}
            clone_dialog = <CrawradCloneDialog> {}
            component_rename_dialog = <CrawradComponentRenameDialog> {}
            actions_dialog = <CrawradActionsDialog> {}
            standard_dialog = <CrawradStandardDialog> {}
            imagelist_dialog = <CrawradImagelistDialog> {}
            addicon_dialog = <CrawradAddiconDialog> {}
            platform_dialog = <CrawradPlatformDialog> {}
            quit_dialog = <CrawradQuitDialog> {}
            // The IDE's one tooltip, styled as the generated app's.
            ide_tooltip = <Tooltip> {
                content: <View> {
                    flow: Overlay, width: Fit, height: Fit,
                    <RoundedView> {
                        width: Fit, height: Fit,
                        padding: { left: 8.0, right: 8.0, top: 4.0, bottom: 4.0 },
                        draw_bg: { color: (CRAWRAD_FLUTUANTE), border_size: 1.0, border_color: (CRAWRAD_BORDA_CONTROLE), border_radius: 3.0 }
                        tooltip_label = <Label> {
                            width: Fit,
                            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }, color: (CRAWRAD_TEXTO_PRIMARIO) }
                        }
                    }
                }
            }
            form_check_tip = <FormCheckTip> {}
            recover_dialog = <CrawradRecoverDialog> {}
            options_dialog = <CrawradOptionsDialog> {}
            project_options_dialog = <CrawradProjectOptionsDialog> {}
            color_dialog = <CrawradColorDialog> {}
            newproject_dialog = <CrawradNewprojectDialog> {}
            creating_dialog = <CrawradCreatingDialog> {}
            icons_dialog = <CrawradIconsDialog> {}
            memory_dialog = <CrawradMemoryDialog> {}
            environment_dialog = <CrawradEnvironmentDialog> {}
            about_dialog = <CrawradAboutDialog> {}
            model_effort_dialog = <CrawradModelEffortDialog> {}
            acp_diagnostic_dialog = <CrawradAcpDiagnosticDialog> {}
            note_dialog = <CrawradNoteDialog> {}
            goto_dialog = <CrawradGotoDialog> {}
            quick_open_dialog = <CrawradQuickOpenDialog> {}
            inherit_form_dialog = <CrawradInheritFormDialog> {}
            new_component_dialog = <CrawradNewComponentDialog> {}
            build_dialog = <CrawradBuildDialog> {}
            build_run_dialog = <CrawradBuildRunDialog> {}
            shrink_dialog = <CrawradDialogVeil> {
                dlg = <ShrinkDialogView> {
                    visible: true,
                    show_bg: false,
                }
            }
            permission_dialog = <CrawradPermissionDialog> {}
            templates_dialog = <CrawradTemplatesDialog> {}
            save_template_dialog = <CrawradSaveTemplateDialog> {}
        }
    }
}
