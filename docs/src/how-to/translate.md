# Translate your app

You write the texts of your app in English. The **Translations** tab keeps the
other languages, in one file each: `locales/pt-BR.toml`, `locales/es.toml`.

## Translate the texts of the forms

1. Open a form and select the **Translations** tab, at the bottom of the Designer.
2. Select **+ Language…** and type its code (for example, `pt-BR`).
3. Type the translation of each text in the column of the language.

A text without a translation shows in English. A text whose English changed after
it was translated is marked, so that you can review it.

The app starts in the language of the system. To change it while the app runs,
call `set_language` on the form:

```rust,ignore
self.set_language("pt-BR");
```

## Translate the texts of your code

Texts that your code builds are not on any form. Say them with a key of your own:

```rust,ignore
use crate::locales::say;

let when = say("app.today", "Today, {time}").replace("{time}", &time);
```

Save the file. The text appears in **Translations**, in the group **Code**, and is
translated like the others. Write the key and the English text in place, as above:
CrawRAD reads them from the call.

`crate::locales` exists from the moment the project has its first language and is
generated.
