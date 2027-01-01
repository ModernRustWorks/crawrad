# Open a finished program

The **Demos** screen shows programs made in CrawRAD from beginning to end: desktop
programs, games, phone apps. See what one does, open a copy of it, run it and change it.

## See the demos

1. Choose **Help ▸ Demos...**, or **Demos…** on the Welcome page.
2. Choose a group on the left, or type in **Search demos…**. The search looks in the name,
   in the description and in what the demo shows: `SQLite`, `Scenes`, `Touch`.
3. Click a demo. The right side says what it is, what it shows and where it runs.

![The Demos screen, with the groups, the cards and the demo picked](../images/how-to/demos/demos.png)

**See the source** opens the folder of the demo on GitHub, in your browser.

## Open one

1. In **Folder**, keep the folder it suggests or type another. **…** asks where the project
   goes, and the demo gets a folder of its own there.
2. Click **Open demo**.

The copy is a project of yours, open and ready for **Run**. The original stays in the
gallery: open it again whenever you want to start over.

A folder that already has something is refused and nothing in it is touched. **Cancel** while
a demo is being copied keeps nothing.

## Without a network

The demos come from [crawrad-demos](https://github.com/ModernRustWorks/crawrad-demos), and
the ones of the last time stay on your computer. With no network they still show, and the
last line of the screen says that they are the ones of last time. The first time needs the
network, and `git` on the computer: **Try again** asks once more.

Each version of CrawRAD brings the demos made for it.

## From an agent

An agent lists the demos with `demos.list` and copies one with `demos.copy`, and then opens
it with `project.open`.
