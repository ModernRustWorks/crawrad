<div align="center">

<img src="docs/src/images/crawrad-icon.png" width="96" alt="CrawRAD crab icon">

# CrawRAD Roadmap

**A RAD IDE for Rust.** Drop components on a form, set them in the Object Inspector,
double-click to write the event, build a native app.

![status](https://img.shields.io/badge/status-pre--Beta-orange)
![rust](https://img.shields.io/badge/Rust-edition%202024-b7410e)
![targets](https://img.shields.io/badge/targets-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Web-555)
![components](https://img.shields.io/badge/components-51-2f7d4f)

[Today](#-today) · [Before the Beta](#-before-the-beta) · [After the Beta](#-after-the-beta)

</div>

---

```mermaid
timeline
    title Where CrawRAD stands
    Aug 2026 : Core restart on a measured design
    Now      : Pre-Beta, every item below "Today" merged and running
    Beta     : Manual, examples, crash reports with file and line
    After    : Git, PortaDB, Android, panic trace viewer, templates gallery
```

| Legend | |
|:--:|---|
| ✅ | Merged and working in the IDE |
| 🚧 | In progress for the Beta |
| 🗓️ | Planned after the Beta, with an open issue |

---

## ✅ Today

<table>
<tr><td width="50%" valign="top">

### 🎨 Visual designer
- Form Designer with snap, grid, zoom and Tab order badges
- Object Inspector with typed editors per property type
- Collection editors: Grid columns, StatusBar panels, TreeView items
- **Visual form inheritance**, inherited events, New Inherited Form
- **Form checker**: problems pinned on the canvas, one-click fixes
- **Sizes tab**: the form at several sizes, overflows in red
- **Translations**: preview the form, or run the app, in any language
- **Component picker** at the top of the Object Inspector: reach any
  component of the form from one list

</td><td width="50%" valign="top">

### 🧩 Components
- **51 components** on five palette pages, with the classic events of
  their kind ([reference](docs/src/reference/components.md))
- **Data Grid bound to a table**: real rows at design time, typed columns,
  sort, group, totals, filter row, in-cell editing with write-back
- Dataset with Browse, Edit and Insert on our own data engine
- **Your own components**: inherit a native one, or install a package
  with no restart

</td></tr>
<tr><td valign="top">

### ⌨️ Code editor
- rust-analyzer: completion in three columns, hover cards, code lenses,
  diagnostics, code actions
- Code templates (`Ctrl+J`), change bars, bookmarks, breadcrumb
- **Local file history** with diff and restore
- **Notes**: docs, notes and comments outside the source, rendered
  into rustdoc, with the `crawrad note` CLI

</td><td valign="top">

### 🔨 Build, run and test
- Build window with live progress and a real Cancel
- Run on desktop; **a Web App runs as WebAssembly in the browser**
- Your app's panic lands in the Problems panel and the editor
- **Tests panel**: `cargo test` as a tree, a click goes to the assert
- Release report: size per build, Size page, Shrink dialog
- Seven project templates ([reference](docs/src/reference/templates.md))
- Example projects that cannot rot: the Windows gate builds every one of
  them ([examples/](examples/))

</td></tr>
<tr><td valign="top">

### 🤖 AI and automation
- **MCP server**: an agent or a script drives the whole IDE: design,
  code, build, run, screen capture
- **Aefos AI** chat sees the form and the selection; explain, review, fix
- Rust teacher mode: `/teach`, `/why`, `/fix-explain`

</td><td valign="top">

### 🖥️ The IDE itself
- Two keymaps, Modern and Classic, plus a command palette
  ([commands](docs/src/reference/commands.md),
  [shortcuts](docs/src/reference/shortcuts.md))
- Welcome page, auto save, recovery of unsaved work
- Desktop layouts per project; settings in SQLite
- **The manual** in mdBook: tutorials, how-to, reference, concepts
  ([docs/src](docs/src/))
- A panic with no console still leaves a record: the crash report is written
  to disk first, and the box then says where it is

</td></tr>
</table>

---

## 🚧 Before the Beta

| | Item | Why it matters |
|:--:|---|---|
| 📸 | **Pictures for the manual**: every tutorial step done in the real IDE and captured | The manual has 30 pages and 4 images, so the steps are written and not shown |

---

## 🗓️ After the Beta

| Area | Planned | Issue |
|---|---|:--:|
| 🐞 Debugging | Panic trace viewer for your running app: your frames first, a click opens the line | [#152](https://github.com/ModernRustWorks/crawrad/issues/152) |
| 🌿 Source control | Git inside the IDE: changes, gutter diff, branches, history, conflicts | [#153](https://github.com/ModernRustWorks/crawrad/issues/153) |
| 🗄️ Data | **PortaDB**: one database layer, a provider per engine, SQL checked at compile time | [#154](https://github.com/ModernRustWorks/crawrad/issues/154) |
| 🌐 Web | Live reload | [#155](https://github.com/ModernRustWorks/crawrad/issues/155) |
| 🌐 Web | Publish as a static folder | [#156](https://github.com/ModernRustWorks/crawrad/issues/156) |
| 📱 Mobile | Run on an Android device or emulator | [#157](https://github.com/ModernRustWorks/crawrad/issues/157) |
| 🧰 Toolchain | Missing targets (wasm32, Android) installed in one click | [#158](https://github.com/ModernRustWorks/crawrad/issues/158) |
| ▶️ Run | Build progress for web and mobile Run | [#159](https://github.com/ModernRustWorks/crawrad/issues/159) |
| 🗂️ Templates | Installable templates with wizards and a public gallery | [#160](https://github.com/ModernRustWorks/crawrad/issues/160) |
| 🎮 Templates | Game projects: design the flow visually | [#161](https://github.com/ModernRustWorks/crawrad/issues/161) |
| ⚡ Templates | GPU projects with CUDA | [#162](https://github.com/ModernRustWorks/crawrad/issues/162) |
| ⛓️ Templates | Educational blockchain | [#163](https://github.com/ModernRustWorks/crawrad/issues/163) |
| 🎨 Editor | Colour schemes | [#164](https://github.com/ModernRustWorks/crawrad/issues/164) |
| 🌍 Editor | Any language through installable language packages | [#165](https://github.com/ModernRustWorks/crawrad/issues/165) |
| 🐍 Editor | Python with Rust through PyO3 | [#166](https://github.com/ModernRustWorks/crawrad/issues/166) |
| ✔️ Quality | Lint manager for rustc, Clippy and custom rules | [#167](https://github.com/ModernRustWorks/crawrad/issues/167) |
| 💻 Terminal | Built-in terminal panel | [#168](https://github.com/ModernRustWorks/crawrad/issues/168) |
| 📝 Notes | The note command for any editor, as the `crawrad` crate on crates.io | [#263](https://github.com/ModernRustWorks/crawrad/issues/263) |

<div align="center">

---

<sub>This page lists only what is merged (✅) or has an open issue (🚧 🗓️). Nothing here is a promise without a plan behind it.</sub>

</div>
