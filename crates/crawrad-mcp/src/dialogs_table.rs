//! **Generated** by `tools/gen_dialog_table.py` from the shell's dialog DSL:
//! what is inside each dialog `view.get_dialog` reads (#339). Do not edit;
//! run the generator, then `cargo fmt`. `every_generated_dialog_matches_its_dsl`
//! fails when
//! this table and the DSL drift apart.

use super::dialogs::{ControlKind, ControlSpec, DialogSpec, ListSpec};
use crawrad_note::note;

const fn one(name: &'static str, kind: ControlKind) -> ControlSpec {
    ControlSpec {
        name,
        kind,
        count: 1,
        text_of: "",
    }
}

#[note("dialogs-table-items")]
pub const ITEMS: DialogSpec = DialogSpec {
    name: "items",
    root: ["items_dialog", "dlg"],
    controls: &[
        one("items_title", ControlKind::Label),
        one("items_owner", ControlKind::Label),
        one("btn_new_item", ControlKind::Button),
        one("btn_new_subitem", ControlKind::Button),
        one("btn_separator", ControlKind::Button),
        one("btn_delete", ControlKind::Button),
        one("btn_move_up", ControlKind::Button),
        one("btn_move_down", ControlKind::Button),
        one("text_label", ControlKind::Label),
        one("item_text", ControlKind::Text),
        one("item_shortcut", ControlKind::Text),
        one("item_action", ControlKind::Drop),
        one("item_click", ControlKind::Button),
        one("image_label", ControlKind::Label),
        one("item_image", ControlKind::Text),
        one("item_expanded", ControlKind::Check),
        one("props_note", ControlKind::Label),
        one("items_ok", ControlKind::Button),
        one("items_cancel", ControlKind::Button),
        one("items_apply", ControlKind::Button),
    ],
};

#[note("dialogs-table-lines")]
pub const LINES: DialogSpec = DialogSpec {
    name: "lines",
    root: ["lines_dialog", "dlg"],
    controls: &[
        one("lines_title", ControlKind::Label),
        one("lines_owner", ControlKind::Label),
        one("lines_text", ControlKind::Text),
        one("lines_count", ControlKind::Label),
        one("lines_ok", ControlKind::Button),
        one("lines_cancel", ControlKind::Button),
        one("lines_apply", ControlKind::Button),
    ],
};

#[note("dialogs-table-rename")]
pub const RENAME: DialogSpec = DialogSpec {
    name: "rename",
    root: ["rename_dialog", "dlg"],
    controls: &[
        one("rename_title", ControlKind::Label),
        one("rename_what", ControlKind::Label),
        one("rename_input", ControlKind::Text),
        one("rename_preview", ControlKind::Label),
        one("rename_ok", ControlKind::Button),
        one("rename_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-name")]
pub const NAME: DialogSpec = DialogSpec {
    name: "name",
    root: ["name_dialog", "dlg"],
    controls: &[
        one("rename_title", ControlKind::Label),
        one("rename_what", ControlKind::Label),
        one("rename_input", ControlKind::Text),
        one("rename_preview", ControlKind::Label),
        one("rename_ok", ControlKind::Button),
        one("rename_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-clone")]
pub const CLONE: DialogSpec = DialogSpec {
    name: "clone",
    root: ["clone_dialog", "dlg"],
    controls: &[
        one("clone_title", ControlKind::Label),
        one("clone_url", ControlKind::Text),
        one("clone_folder", ControlKind::Text),
        one("clone_browse", ControlKind::Button),
        one("clone_says", ControlKind::Label),
        one("clone_ok", ControlKind::Button),
        one("clone_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-component-rename")]
pub const COMPONENT_RENAME: DialogSpec = DialogSpec {
    name: "component_rename",
    root: ["component_rename_dialog", "dlg"],
    controls: &[
        one("comp_rename_title", ControlKind::Label),
        one("check_comp", ControlKind::Check),
        one("detail_comp", ControlKind::Label),
        one("check_handlers", ControlKind::Check),
        one("detail_handlers", ControlKind::Label),
        one("check_refs", ControlKind::Check),
        one("detail_refs", ControlKind::Label),
        one("comp_rename_footer_note", ControlKind::Label),
        one("comp_rename_all", ControlKind::Button),
        one("comp_rename_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-actions")]
pub const ACTIONS: DialogSpec = DialogSpec {
    name: "actions",
    root: ["actions_dialog", "dlg"],
    controls: &[
        one("act_back", ControlKind::Button),
        one("crumb_prev", ControlKind::Label),
        one("actions_title", ControlKind::Label),
        one("act_new", ControlKind::Button),
        one("act_standard", ControlKind::Button),
        one("act_delete", ControlKind::Button),
        one("act_up", ControlKind::Button),
        one("act_down", ControlKind::Button),
        one("act_fields", ControlKind::Button),
        one("act_footer_note", ControlKind::Label),
        one("act_close", ControlKind::Button),
    ],
};

#[note("dialogs-table-standard")]
pub const STANDARD: DialogSpec = DialogSpec {
    name: "standard",
    root: ["standard_dialog", "dlg"],
    controls: &[
        one("std_title", ControlKind::Label),
        one("std_ok", ControlKind::Button),
        one("std_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-imagelist")]
pub const IMAGELIST: DialogSpec = DialogSpec {
    name: "imagelist",
    root: ["imagelist_dialog", "dlg"],
    controls: &[
        one("iml_title", ControlKind::Label),
        one("iml_add", ControlKind::Button),
        one("iml_replace", ControlKind::Button),
        one("iml_delete", ControlKind::Button),
        one("iml_clear", ControlKind::Button),
        one("iml_size_label", ControlKind::Label),
        one("iml_size", ControlKind::Drop),
        one("iml_count", ControlKind::Label),
        one("iml_index", ControlKind::Label),
        one("iml_name", ControlKind::Label),
        one("iml_size_of", ControlKind::Label),
        one("iml_previa", ControlKind::Label),
        one("iml_nota", ControlKind::Label),
        one("iml_ok", ControlKind::Button),
        one("iml_cancel", ControlKind::Button),
        one("iml_apply", ControlKind::Button),
    ],
};

#[note("dialogs-table-addicon")]
pub const ADDICON: DialogSpec = DialogSpec {
    name: "addicon",
    root: ["addicon_dialog", "dlg"],
    controls: &[
        one("add_title", ControlKind::Label),
        one("novo_nome", ControlKind::Text),
        one("novo_simbolo", ControlKind::Text),
        one("novo_categoria", ControlKind::Text),
        one("novo_add", ControlKind::Button),
        one("add_ok", ControlKind::Button),
        one("add_close", ControlKind::Button),
    ],
};

#[note("dialogs-table-platform")]
pub const PLATFORM: DialogSpec = DialogSpec {
    name: "platform",
    root: ["platform_dialog", "dlg"],
    controls: &[
        one("platform_title", ControlKind::Label),
        one("platform_question", ControlKind::Label),
        one("platform_hint", ControlKind::Label),
        one("platform_desktop", ControlKind::Button),
        one("platform_web", ControlKind::Button),
        one("platform_mobile", ControlKind::Button),
        one("platform_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-quit")]
pub const QUIT: DialogSpec = DialogSpec {
    name: "quit",
    root: ["quit_dialog", "dlg"],
    controls: &[
        one("quit_title", ControlKind::Label),
        one("quit_pergunta", ControlKind::Label),
        one("quit_arquivo", ControlKind::Label),
        one("quit_aviso", ControlKind::Label),
        one("quit_save", ControlKind::Button),
        one("quit_discard", ControlKind::Button),
        one("quit_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-recover")]
pub const RECOVER: DialogSpec = DialogSpec {
    name: "recover",
    root: ["recover_dialog", "dlg"],
    controls: &[
        one("rec_recover", ControlKind::Button),
        one("rec_discard", ControlKind::Button),
        one("rec_later", ControlKind::Button),
    ],
};

#[note("dialogs-table-project-options")]
pub const PROJECT_OPTIONS: DialogSpec = DialogSpec {
    name: "project_options",
    root: ["project_options_dialog", "dlg"],
    controls: &[
        one("popt_title", ControlKind::Label),
        one("popt_close", ControlKind::Button),
        one("popt_page_app", ControlKind::Row),
        one("popt_page_log", ControlKind::Row),
        one("popt_page_lints", ControlKind::Row),
        one("popt_title_input", ControlKind::Text),
        one("popt_load_btn", ControlKind::Button),
        one("popt_default_btn", ControlKind::Button),
        one("popt_caption_lbl", ControlKind::Label),
        one("plog_enabled", ControlKind::Check),
        one("plog_name", ControlKind::Text),
        one("plog_m0", ControlKind::Button),
        one("plog_m1", ControlKind::Button),
        one("plog_m2", ControlKind::Button),
        one("plog_m3", ControlKind::Button),
        one("plog_m4", ControlKind::Button),
        one("plog_today", ControlKind::Label),
        one("plog_f0", ControlKind::Button),
        one("plog_f1", ControlKind::Button),
        one("plog_user_dir", ControlKind::Label),
        one("plog_f2", ControlKind::Button),
        one("plog_custom", ControlKind::Text),
        one("plog_browse", ControlKind::Button),
        one("plog_debug", ControlKind::Drop),
        one("plog_release", ControlKind::Drop),
        one("plog_new", ControlKind::Drop),
        one("plog_keep", ControlKind::Text),
        one("plog_sample", ControlKind::Button),
        one("popt_error_lbl", ControlKind::Label),
        one("popt_ok", ControlKind::Button),
        one("popt_cancel", ControlKind::Button),
        one("profile_0", ControlKind::Button),
        one("profile_1", ControlKind::Button),
        one("profile_2", ControlKind::Button),
        one("add_box", ControlKind::Text),
        one("add", ControlKind::Button),
    ],
};

#[note("dialogs-table-color")]
pub const COLOR: DialogSpec = DialogSpec {
    name: "color",
    root: ["color_dialog", "dlg"],
    controls: &[
        one("color_title", ControlKind::Label),
        one("color_hex", ControlKind::Text),
        one("color_alpha", ControlKind::Text),
        one("color_red", ControlKind::Text),
        one("color_green", ControlKind::Text),
        one("color_blue", ControlKind::Text),
        one("color_error", ControlKind::Label),
        one("color_ok", ControlKind::Button),
        one("color_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-creating")]
pub const CREATING: DialogSpec = DialogSpec {
    name: "creating",
    root: ["creating_dialog", "dlg"],
    controls: &[
        one("cr_title", ControlKind::Label),
        one("cr_onde", ControlKind::Label),
        one("cr_passo", ControlKind::Label),
        one("cr_tempo", ControlKind::Label),
        one("cr_desfecho", ControlKind::Label),
        one("cr_fechar", ControlKind::Button),
    ],
};

#[note("dialogs-table-icons")]
pub const ICONS: DialogSpec = DialogSpec {
    name: "icons",
    root: ["icons_dialog", "dlg"],
    controls: &[
        one("ic_title", ControlKind::Label),
        one("ic_nota", ControlKind::Label),
        one("ic_fechar", ControlKind::Button),
    ],
};

#[note("dialogs-table-memory")]
pub const MEMORY: DialogSpec = DialogSpec {
    name: "memory",
    root: ["memory_dialog", "dlg"],
    controls: &[
        one("mem_title", ControlKind::Label),
        one("mem_subtitle", ControlKind::Label),
        one("mem_input", ControlKind::Text),
        one("mem_counter", ControlKind::Label),
        one("mem_cancel", ControlKind::Button),
        one("mem_save", ControlKind::Button),
    ],
};

#[note("dialogs-table-about")]
pub const ABOUT: DialogSpec = DialogSpec {
    name: "about",
    root: ["about_dialog", "dlg"],
    controls: &[
        one("about_close", ControlKind::Button),
        one("btn_home", ControlKind::Button),
        one("btn_about_ok", ControlKind::Button),
    ],
};

#[note("dialogs-table-model-effort")]
pub const MODEL_EFFORT: DialogSpec = DialogSpec {
    name: "model_effort",
    root: ["model_effort_dialog", "dlg"],
    controls: &[
        one("me_title", ControlKind::Label),
        one("btn_me_ok", ControlKind::Button),
        one("me_agent", ControlKind::Drop),
        one("me_model_label", ControlKind::Label),
        one("me_model", ControlKind::Drop),
        one("me_effort", ControlKind::Drop),
        one("cb_field", ControlKind::Button),
        one("cb_item", ControlKind::Button),
    ],
};

#[note("dialogs-table-acp-diagnostic")]
pub const ACP_DIAGNOSTIC: DialogSpec = DialogSpec {
    name: "acp_diagnostic",
    root: ["acp_diagnostic_dialog", "dlg"],
    controls: &[
        one("diag_title", ControlKind::Label),
        one("diag_status", ControlKind::Label),
        one("diag_check_0", ControlKind::Label),
        one("diag_check_1", ControlKind::Label),
        one("diag_check_2", ControlKind::Label),
        one("diag_check_3", ControlKind::Label),
        one("diag_config_path", ControlKind::Label),
        one("diag_detected_agents", ControlKind::Label),
        one("diag_act_0", ControlKind::Button),
        one("diag_act_1", ControlKind::Button),
        one("diag_act_2", ControlKind::Button),
        one("diag_act_3", ControlKind::Button),
        one("diag_act_4", ControlKind::Button),
        one("diag_act_5", ControlKind::Button),
        one("diag_act_6", ControlKind::Button),
        one("diag_act_7", ControlKind::Button),
        one("diag_close", ControlKind::Button),
    ],
};

#[note("dialogs-table-note")]
pub const NOTE: DialogSpec = DialogSpec {
    name: "note",
    root: ["note_dialog", "dlg"],
    controls: &[
        one("note_title", ControlKind::Label),
        one("note_subtitle", ControlKind::Label),
        one("note_badge", ControlKind::Label),
        one("note_location_right", ControlKind::Label),
        one("note_item", ControlKind::Label),
        one("note_code", ControlKind::Label),
        one("note_sec_summary", ControlKind::Button),
        one("note_sec_examples", ControlKind::Button),
        one("note_sec_errors", ControlKind::Button),
        one("note_sec_panics", ControlKind::Button),
        one("note_sec_safety", ControlKind::Button),
        one("note_sec_link", ControlKind::Button),
        one("note_suggest", ControlKind::Label),
        one("note_title_input", ControlKind::Text),
        one("note_tag_input", ControlKind::Text),
        one("note_tab_edit", ControlKind::Button),
        one("note_tab_preview", ControlKind::Button),
        one("note_tab_hint", ControlKind::Label),
        one("note_content_input", ControlKind::Text),
        one("note_warning", ControlKind::Label),
        one("note_status", ControlKind::Label),
        one("note_resolve", ControlKind::Button),
        one("note_test_result", ControlKind::Label),
        one("note_test", ControlKind::Button),
        one("note_cancel", ControlKind::Button),
        one("note_save", ControlKind::Button),
    ],
};

#[note("dialogs-table-goto")]
pub const GOTO: DialogSpec = DialogSpec {
    name: "goto",
    root: ["goto_dialog", "dlg"],
    controls: &[
        one("goto_title", ControlKind::Label),
        one("goto_help", ControlKind::Label),
        one("goto_input", ControlKind::Text),
        one("goto_confirm", ControlKind::Button),
        one("goto_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-quick-open")]
pub const QUICK_OPEN: DialogSpec = DialogSpec {
    name: "quick_open",
    root: ["quick_open_dialog", "dlg"],
    controls: &[
        one("quick_title", ControlKind::Label),
        one("quick_input", ControlKind::Text),
        one("quick_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-inherit-form")]
pub const INHERIT_FORM: DialogSpec = DialogSpec {
    name: "inherit_form",
    root: ["inherit_form_dialog", "dlg"],
    controls: &[
        one("inh_close", ControlKind::Button),
        one("inh_filter", ControlKind::Text),
        one("inh_summary", ControlKind::Label),
        one("inh_parts", ControlKind::Label),
        one("inh_name", ControlKind::Text),
        one("inh_problem", ControlKind::Label),
        one("inh_files", ControlKind::Label),
        one("inh_struct", ControlKind::Label),
        one("inh_cancel", ControlKind::Button),
        one("inh_create", ControlKind::Button),
        one("nc_pname", ControlKind::Text),
        one("nc_pty", ControlKind::Text),
        one("nc_pdefault", ControlKind::Text),
        one("nc_pcat", ControlKind::Text),
        one("nc_phint", ControlKind::Text),
        one("nc_pdel", ControlKind::Button),
    ],
};

#[note("dialogs-table-new-component")]
pub const NEW_COMPONENT: DialogSpec = DialogSpec {
    name: "new_component",
    root: ["new_component_dialog", "dlg"],
    controls: &[
        one("nc_title", ControlKind::Label),
        one("nc_step_label", ControlKind::Label),
        one("nc_close", ControlKind::Button),
        one("nc_name", ControlKind::Text),
        one("nc_base", ControlKind::Drop),
        one("nc_scope_project", ControlKind::Button),
        one("nc_scope_mine", ControlKind::Button),
        one("nc_scope_hint", ControlKind::Label),
        one("nc_add_prop", ControlKind::Button),
        one("nc_gets", ControlKind::Label),
        one("nc_error", ControlKind::Label),
        one("nc_cancel", ControlKind::Button),
        one("nc_back", ControlKind::Button),
        one("nc_next", ControlKind::Button),
        one("nc_create", ControlKind::Button),
    ],
};

#[note("dialogs-table-build-run")]
pub const BUILD_RUN: DialogSpec = DialogSpec {
    name: "build_run",
    root: ["build_run_dialog", "dlg"],
    controls: &[
        one("run_title", ControlKind::Label),
        one("run_action", ControlKind::Label),
        one("run_counter", ControlKind::Label),
        one("run_output", ControlKind::Label),
        one("run_elapsed", ControlKind::Label),
        one("run_cancel", ControlKind::Button),
    ],
};

#[note("dialogs-table-permission")]
pub const PERMISSION: DialogSpec = DialogSpec {
    name: "permission",
    root: ["permission_dialog", "dlg"],
    controls: &[
        one("perm_title", ControlKind::Label),
        one("perm_pergunta", ControlKind::Label),
        one("perm_badge", ControlKind::Label),
        one("perm_detalhes", ControlKind::Label),
        one("perm_alvo", ControlKind::Label),
        one("perm_deny", ControlKind::Button),
        one("perm_allow_session", ControlKind::Button),
        one("perm_allow_once", ControlKind::Button),
    ],
};

#[note("dialogs-table-templates")]
pub const TEMPLATES: DialogSpec = DialogSpec {
    name: "templates",
    root: ["templates_dialog", "dlg"],
    controls: &[
        one("tpl_title", ControlKind::Label),
        one("tpl_btn_new", ControlKind::Button),
        one("tpl_btn_duplicate", ControlKind::Button),
        one("tpl_btn_import", ControlKind::Button),
        one("tpl_btn_export", ControlKind::Button),
        one("tpl_trigger", ControlKind::Text),
        one("tpl_desc", ControlKind::Text),
        one("tpl_body", ControlKind::Text),
        one("tpl_preview_head", ControlKind::Label),
        one("tpl_preview", ControlKind::Label),
        one("tpl_delete", ControlKind::Button),
        one("tpl_problem", ControlKind::Label),
        one("tpl_cancel", ControlKind::Button),
        one("tpl_save", ControlKind::Button),
    ],
};

#[note("dialogs-table-save-template")]
pub const SAVE_TEMPLATE: DialogSpec = DialogSpec {
    name: "save_template",
    root: ["save_template_dialog", "dlg"],
    controls: &[
        one("title", ControlKind::Label),
        one("btn_close", ControlKind::Button),
        one("inp_name", ControlKind::Text),
        one("inp_category", ControlKind::Text),
        one("inp_description", ControlKind::Text),
        one("inp_extra", ControlKind::Text),
        one("btn_add", ControlKind::Button),
        one("lbl_dest", ControlKind::Label),
        one("btn_cancel", ControlKind::Button),
        one("btn_save", ControlKind::Button),
    ],
};

#[note("dialogs-table-demos")]
pub const DEMOS: DialogSpec = DialogSpec {
    name: "demos",
    root: ["demos_dialog", "dlg"],
    controls: &[
        one("dem_search", ControlKind::Text),
        one("dem_close", ControlKind::Button),
        one("dem_nothing", ControlKind::Label),
        one("dem_retry", ControlKind::Button),
        one("dem_name", ControlKind::Label),
        one("dem_folder", ControlKind::Text),
        one("dem_browse", ControlKind::Button),
        one("dem_source", ControlKind::Button),
        one("dem_open", ControlKind::Button),
        one("dem_cancel", ControlKind::Button),
        one("dem_line", ControlKind::Label),
    ],
};

#[note("dialogs-table-generated")]
pub const GENERATED: [DialogSpec; 31] = [
    ITEMS,
    LINES,
    RENAME,
    NAME,
    CLONE,
    COMPONENT_RENAME,
    ACTIONS,
    STANDARD,
    IMAGELIST,
    ADDICON,
    PLATFORM,
    QUIT,
    RECOVER,
    PROJECT_OPTIONS,
    COLOR,
    CREATING,
    ICONS,
    MEMORY,
    ABOUT,
    MODEL_EFFORT,
    ACP_DIAGNOSTIC,
    NOTE,
    GOTO,
    QUICK_OPEN,
    INHERIT_FORM,
    NEW_COMPONENT,
    BUILD_RUN,
    PERMISSION,
    TEMPLATES,
    SAVE_TEMPLATE,
    DEMOS,
];

/// The lists drawn row by row, with what each row has.
pub const LISTS: &[ListSpec] = &[
    ListSpec {
        root: "items_dialog",
        name: "items_list",
        controls: &[
            one("rotulo", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "actions_dialog",
        name: "cat_list",
        controls: &[
            one("rotulo", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "actions_dialog",
        name: "act_list",
        controls: &[
            one("rotulo", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "standard_dialog",
        name: "std_list",
        controls: &[
            one("nome", ControlKind::Label),
            one("alvo", ControlKind::Button),
            one("marca", ControlKind::Check),
        ],
    },
    ListSpec {
        root: "imagelist_dialog",
        name: "iml_grid",
        controls: &[
            one("c0.cel_simbolo", ControlKind::Label),
            one("c0.cel_indice", ControlKind::Label),
            one("c0.alvo", ControlKind::Button),
            one("c1.cel_simbolo", ControlKind::Label),
            one("c1.cel_indice", ControlKind::Label),
            one("c1.alvo", ControlKind::Button),
            one("c2.cel_simbolo", ControlKind::Label),
            one("c2.cel_indice", ControlKind::Label),
            one("c2.alvo", ControlKind::Button),
            one("c3.cel_simbolo", ControlKind::Label),
            one("c3.cel_indice", ControlKind::Label),
            one("c3.alvo", ControlKind::Button),
            one("c4.cel_simbolo", ControlKind::Label),
            one("c4.cel_indice", ControlKind::Label),
            one("c4.alvo", ControlKind::Button),
            one("c5.cel_simbolo", ControlKind::Label),
            one("c5.cel_indice", ControlKind::Label),
            one("c5.alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "addicon_dialog",
        name: "add_list",
        controls: &[
            one("rotulo", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "recover_dialog",
        name: "rec_list",
        controls: &[
            one("marca", ControlKind::Check),
            one("file", ControlKind::Label),
            one("copy", ControlKind::Label),
            one("disk", ControlKind::Label),
        ],
    },
    ListSpec {
        root: "options_dialog",
        name: "opt_tree",
        controls: &[
            one("nome", ControlKind::Label),
            one("alvo", ControlKind::Button),
            one("rotulo", ControlKind::Label),
        ],
    },
    ListSpec {
        root: "options_dialog",
        name: "opt_keymap_list",
        controls: &[
            one("key_cmd", ControlKind::Label),
            one("key_binding", ControlKind::Label),
        ],
    },
    ListSpec {
        root: "options_dialog",
        name: "opt_reg_list",
        controls: &[
            one("reg_agent_name", ControlKind::Label),
            one("reg_agent_badge", ControlKind::Label),
            one("reg_installed_lbl", ControlKind::Label),
            one("reg_agent_action", ControlKind::Button),
            one("reg_agent_desc", ControlKind::Label),
            one("reg_tag_0_lbl", ControlKind::Label),
            one("reg_tag_1_lbl", ControlKind::Label),
            one("reg_tag_2_lbl", ControlKind::Label),
            one("reg_tag_3_lbl", ControlKind::Label),
            one("reg_agent_repo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "project_options_dialog",
        name: "list",
        controls: &[one("remove", ControlKind::Button)],
    },
    ListSpec {
        root: "newproject_dialog",
        name: "list",
        controls: &[
            one("name", ControlKind::Label),
            one("category", ControlKind::Label),
            one("description", ControlKind::Label),
            one("hit", ControlKind::Button),
            one("remove", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "newproject_dialog",
        name: "gallery",
        controls: &[
            one("name", ControlKind::Label),
            one("category", ControlKind::Label),
            one("description", ControlKind::Label),
            one("install", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "newproject_dialog",
        name: "questions",
        controls: &[
            one("prompt", ControlKind::Label),
            one("hint", ControlKind::Label),
            one("answer", ControlKind::Text),
        ],
    },
    ListSpec {
        root: "newproject_dialog",
        name: "steps",
        controls: &[
            one("title", ControlKind::Label),
            one("chosen", ControlKind::Label),
            one("hit", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "icons_dialog",
        name: "ic_list",
        controls: &[
            one("papel", ControlKind::Label),
            one("nome", ControlKind::Label),
        ],
    },
    ListSpec {
        root: "quick_open_dialog",
        name: "quick_list",
        controls: &[
            one("rotulo", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "inherit_form_dialog",
        name: "inh_list",
        controls: &[
            one("name", ControlKind::Label),
            one("note", ControlKind::Label),
            one("inherits", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "new_component_dialog",
        name: "nc_props_list",
        controls: &[
            one("nc_pname", ControlKind::Text),
            one("nc_pty", ControlKind::Text),
            one("nc_pdefault", ControlKind::Text),
            one("nc_pcat", ControlKind::Text),
            one("nc_phint", ControlKind::Text),
            one("nc_pdel", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "templates_dialog",
        name: "tpl_list",
        controls: &[
            one("sec_label", ControlKind::Label),
            one("trigger", ControlKind::Label),
            one("description", ControlKind::Label),
            one("alvo", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "save_template_dialog",
        name: "rows_list",
        controls: &[
            one("tick", ControlKind::Check),
            one("ph", ControlKind::Text),
            one("prompt", ControlKind::Text),
        ],
    },
    ListSpec {
        root: "save_template_dialog",
        name: "msg_list",
        controls: &[
            one("verb", ControlKind::Label),
            one("text", ControlKind::Label),
        ],
    },
    ListSpec {
        root: "demos_dialog",
        name: "dem_groups",
        controls: &[
            one("name", ControlKind::Label),
            one("count", ControlKind::Label),
            one("hit", ControlKind::Button),
        ],
    },
    ListSpec {
        root: "demos_dialog",
        name: "dem_cards",
        controls: &[
            one("left.name", ControlKind::Label),
            one("left.line", ControlKind::Label),
            one("left.hit", ControlKind::Button),
            one("right.name", ControlKind::Label),
            one("right.line", ControlKind::Label),
            one("right.hit", ControlKind::Button),
        ],
    },
];
