"""Generates crates/crawrad-mcp/src/dialogs_table.rs: what is inside each dialog the
shell draws, read from its DSL, for `view.get_dialog` (#339).

Run from the repository root:  python tools/gen_dialog_table.py
The test `every_generated_dialog_matches_its_dsl` (crates/crawrad-mcp) fails when the
DSL and this table drift apart, in either direction: run this again.

New Project, Build, Options and Environment are written by hand in dialogs.rs (they have
repeated rows with the label that carries their text); every other dialog that
`dsl_main.rs` instantiates is generated here.
"""
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHELL = os.path.join(ROOT, 'crates', 'crawrad-ide', 'src', 'ide_app')
HAND_WRITTEN = {'newproject_dialog', 'build_dialog', 'options_dialog', 'environment_dialog'}


def kind_of(ty):
    """The control kind a widget type is read as, or None when it is not a control."""
    # A widget that IS a dialog's body is not a control in it. Without this
    # `view = <EnvironmentCheckView>` was read as a check box named `view`,
    # because the type's name happens to contain "Check".
    if ty == 'ComboView':
        return 'Drop'
    if ty.endswith('View'):
        return None
    if ty == 'CrawradItemsRow':
        return 'Row'
    if 'Button' in ty or 'Radio' in ty:
        return 'Button'
    if 'Check' in ty:
        return 'Check'
    if 'Drop' in ty or ty == 'ComboView':
        return 'Drop'
    if ty in ('CrawradCampoDenso', 'CrawradPropInput', 'CrawradTextInput', 'CrawradLinesText', 'TextInput') or 'Input' in ty:
        return 'Text'
    if ty in ('CrawradDialogTitle', 'CrawradLabel', 'CrawradLabelMuted', 'CrawradMonoLabel', 'CrawradMonoLabelMuted', 'Label'):
        return 'Label'
    return None


def template_block(text, template):
    start = text.index(f'pub {template} = ')
    nxt = re.search(r'\n\s*pub Crawrad[A-Za-z]+ = ', text[start + 1:])
    return text[start: start + 1 + nxt.start()] if nxt else text[start:]


# Widgets that are a dialog's whole body live in another crate, so the shell's
# DSL names them and stops. Without this the table listed `about` and
# `model_effort` with no controls at all: an agent saw the dialog open and
# could not press OK in it. Measured on 10/12/2026, by opening the dialog and
# asking `view.get_dialog` what it could see.
WIDGETS = os.path.join(ROOT, 'crates', 'makepad-code-editor', 'src')


def widget_blocks():
    """Every `pub Name = ...{...}` in the widget crate, by name."""
    blocks = {}
    for f in sorted(os.listdir(WIDGETS)):
        if not f.endswith('.rs'):
            continue
        text = open(os.path.join(WIDGETS, f), encoding='utf-8').read()
        for m in re.finditer(r'\n    pub ([A-Z][A-Za-z0-9]*) = ', text):
            at = text.index('{', m.end())
            # `pub Name = {{Name}} {` -- the first brace is Makepad's marker
            # for the Rust type, not the body. Matching braces from there
            # closed on `}}` and yielded an empty widget.
            if text.startswith('{{', at):
                at = text.index('{', text.index('}}', at) + 2)
            depth, end = 0, len(text)
            for i in range(at, len(text)):
                if text[i] == '{':
                    depth += 1
                elif text[i] == '}':
                    depth -= 1
                    if depth == 0:
                        end = i + 1
                        break
            blocks[m.group(1)] = text[at:end]
    return blocks


def body_at(text, at):
    """From the `{` at `at` to the brace that closes it, both included."""
    depth = 0
    for i in range(at, len(text)):
        depth += {'{': 1, '}': -1}.get(text[i], 0)
        if depth == 0:
            return text[at:i + 1]
    return text[at:]


LIST = re.compile(r'\b([a-z][a-z_0-9]*) = <PortalList> \{')


def without_lists(block):
    """The block with the inside of each list taken out: what a row has is in `LISTS`."""
    for m in reversed(list(LIST.finditer(block))):
        inside = body_at(block, m.end() - 1)
        block = block[:m.end()] + block[m.end() - 1 + len(inside) - 1:]
    return block


def shell_templates():
    """Every `Name = <Base> {...}` a row can be made of, by name."""
    found = {}
    for folder in ('theme', os.path.join('dialogs', 'dsl')):
        for f in sorted(os.listdir(os.path.join(SHELL, folder))):
            text = open(os.path.join(SHELL, folder, f), encoding='utf-8').read()
            for m in re.finditer(r'\n\s*(?:pub )?(Crawrad\w+|\w+Row) = <\w+> \{', text):
                found.setdefault(m.group(1), body_at(text, m.end() - 1))
    for f in sorted(os.listdir(WIDGETS)):
        if f.endswith('.rs'):
            text = open(os.path.join(WIDGETS, f), encoding='utf-8').read()
            for m in re.finditer(r'\n    (?:pub )?([A-Z]\w+) = <\w+> \{', text):
                found.setdefault(m.group(1), body_at(text, m.end() - 1))
    return found


def row_kind_of(ty):
    """As `kind_of`, with the two that only a row has: its click and a group's name."""
    if ty.startswith('CrawradListRow'):
        return 'Button'
    if ty in ('CheckText', 'CheckMuted'):
        return 'Label'
    return 'Label' if ty.endswith('Label') else kind_of(ty.replace('ItemsRow', 'View'))


def row_controls(block, templates, prefix, into):
    """What a row of a list has, going into the templates it is made of."""
    for name, ty in re.findall(r'(?:\b(\w+) = )?<(\w+)>', block):
        kind = row_kind_of(ty)
        if name and kind:
            if (prefix + name, kind) not in into:
                into.append((prefix + name, kind))
        elif ty in templates:
            row_controls(templates[ty], templates, prefix + (f'{name}.' if name[:1].islower() else ''), into)


def lists():
    """The lists of every dialog, the ones written by hand too."""
    main = open(os.path.join(SHELL, 'dsl_main.rs'), encoding='utf-8').read()
    templates, views = shell_templates(), widget_blocks()
    for instance, template in re.findall(r'\b([a-z_]+_dialog) = <(Crawrad[A-Za-z]+Dialog)>', main):
        block = templates.get(template, '')
        # A list that lives in the widget the dialog is made of
        block += ''.join(views.get(ty, '') for ty in re.findall(r'<([A-Z]\w*View)>', block))
        for m in LIST.finditer(block):
            controls = []
            row_controls(body_at(block, m.end() - 1), templates, '', controls)
            if controls:
                yield instance, m.group(1), controls


def named_controls(block, into):
    for name, ty in re.findall(r'\b([a-z][a-z_0-9]*) = <([A-Za-z]+)', block):
        k = kind_of(ty)
        if k and name != 'dlg' and name not in [c[0] for c in into]:
            into.append((name, k))


def reach_into_widgets(block, controls, blocks, seen=None):
    """Follow `<SomeWidget>` into the crate that defines it, once each."""
    seen = seen if seen is not None else set()
    for ty in re.findall(r'<([A-Z][A-Za-z0-9]*)', block):
        if ty in seen or ty not in blocks:
            continue
        seen.add(ty)
        inner = blocks[ty]
        named_controls(inner, controls)
        reach_into_widgets(inner, controls, blocks, seen)


def dialogs():
    main = open(os.path.join(SHELL, 'dsl_main.rs'), encoding='utf-8').read()
    dsl_dir = os.path.join(SHELL, 'dialogs', 'dsl')
    sources = {f: open(os.path.join(dsl_dir, f), encoding='utf-8').read() for f in sorted(os.listdir(dsl_dir))}
    blocks = widget_blocks()
    for instance, template in re.findall(r'\b([a-z_]+_dialog) = <(Crawrad[A-Za-z]+Dialog)>', main):
        if instance in HAND_WRITTEN:
            continue
        found = [(f, t) for f, t in sources.items() if f'pub {template} = ' in t]
        if not found:
            continue
        f, text = found[0]
        block = template_block(text, template)
        if 'dlg = <' not in block:
            continue
        controls = []
        block = without_lists(block)
        named_controls(block, controls)
        reach_into_widgets(block, controls, blocks)
        yield instance, template, f, controls


NOTES = os.path.join(ROOT, 'crates', 'crawrad-mcp', '.crawrad', 'notes')


def note_of(nid, title, signature, body):
    """Writes the note of a generated item when it has none, and keeps its signature current."""
    path = os.path.join(NOTES, nid + '.md')
    if os.path.exists(path):
        text = open(path, encoding='utf-8').read()
        text = re.sub(r'(?m)^signature: ".*"$', lambda _: f'signature: "{signature}"', text, count=1)
    elif body is None:
        return
    else:
        text = (f'---\nid: {nid}\nkind: doc\ntarget_file: src/dialogs_table.rs\nline_hint: 1\n'
                f'author:\ncreated:\ntitle: "{title}"\ntags: []\nsignature: "{signature}"\n---\n\n{body}')
    open(path, 'w', encoding='utf-8', newline='\n').write(text)


def main():
    out = ['//! **Generated** by `tools/gen_dialog_table.py` from the shell\'s dialog DSL:',
           '//! what is inside each dialog `view.get_dialog` reads (#339). Do not edit;',
           '//! run the generator, then `cargo fmt`. `every_generated_dialog_matches_its_dsl`',
           '//! fails when',
           '//! this table and the DSL drift apart.',
           '',
           'use super::dialogs::{ControlKind, ControlSpec, DialogSpec, ListSpec};',
           'use crawrad_note::note;',
           '',
           'const fn one(name: &\'static str, kind: ControlKind) -> ControlSpec {',
           '    ControlSpec {',
           '        name,',
           '        kind,',
           '        count: 1,',
           '        text_of: "",',
           '    }',
           '}',
           '']
    names = []
    for instance, template, f, controls in dialogs():
        const = instance.replace('_dialog', '').upper()
        names.append(const)
        nid = 'dialogs-table-' + const.lower().replace('_', '-')
        out.append(f'#[note("{nid}")]')
        note_of(nid, const, f'pub const {const} : DialogSpec = DialogSpec',
                f'`{template}` (`dialogs/dsl/{f}`).\n\n# Examples\n\n```rust\n'
                f'use crawrad_mcp::dialogs_table::{const};\n\n'
                f'assert_eq!({const}.name, "{instance.replace("_dialog", "")}");\n```\n')
        out.append(f'pub const {const}: DialogSpec = DialogSpec {{')
        out.append(f'    name: "{instance.replace("_dialog", "")}",')
        out.append(f'    root: ["{instance}", "dlg"],')
        # One control fits on the line; more than one goes one per line.
        # rustfmt decides this, and a generated file that rustfmt would
        # rewrite is a file whose check fails on a clean tree.
        if len(controls) == 1:
            name, k = controls[0]
            out.append(f'    controls: &[one("{name}", ControlKind::{k})],')
        else:
            out.append('    controls: &[')
            for name, k in controls:
                out.append(f'        one("{name}", ControlKind::{k}),')
            out.append('    ],')
        out.append('};')
        out.append('')
    out.append('#[note("dialogs-table-generated")]')
    sig = f'pub const GENERATED : [DialogSpec ; {len(names)}] = [' + ''.join(f'{n} , ' for n in names).rstrip(' ') + ']'
    note_of('dialogs-table-generated', 'GENERATED', sig, None)
    # One name per line: the list is long past what rustfmt keeps on one.
    out.append(f'pub const GENERATED: [DialogSpec; {len(names)}] = [')
    for n in names:
        out.append(f'    {n},')
    out.append('];')
    out.append('')
    out.append('/// The lists drawn row by row, with what each row has.')
    out.append('pub const LISTS: &[ListSpec] = &[')
    for instance, name, controls in lists():
        out.append('    ListSpec {')
        out.append(f'        root: "{instance}",')
        out.append(f'        name: "{name}",')
        out.append('        controls: &[')
        for control, k in controls:
            out.append(f'            one("{control}", ControlKind::{k}),')
        out.append('        ],')
        out.append('    },')
    out.append('];')
    path = os.path.join(ROOT, 'crates', 'crawrad-mcp', 'src', 'dialogs_table.rs')
    open(path, 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    print(f'{len(names)} dialogs written to {path}')


if __name__ == '__main__':
    main()
