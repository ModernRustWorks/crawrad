# Run and debug your app

Shortcuts are given for the default keymap, with the Classic keymap in
brackets. All of them are in the **Run** menu.

## Run

Press <kbd>F5</kbd> (<kbd>F9</kbd>). CrawRAD generates the form code, builds the
project and starts it under the debugger. The first build takes a while; later
ones only rebuild what changed. A web project opens in your browser instead of
a window (see [Publishing your app for the web](../tutorials/publishing-your-app-for-the-web.md)).

To run without the debugger, use **Run Without Debugging**,
<kbd>Ctrl</kbd>+<kbd>F5</kbd> (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F9</kbd>).
Breakpoints are ignored.

A **console program** runs in the **Terminal** panel, with the keyboard in it: what
it writes is there, and it reads what you type. When it ends the terminal waits at
its prompt; the arrow up brings the line back, and `-- ` after it passes arguments:
`cargo run -q -p folder_sizes -- C:\work`. With a breakpoint set, it runs under the
debugger instead, which gives it no keyboard: its last lines are in the **Run and
Debug** panel, under **Output**.

If the build fails, the errors are listed with their file and line.

## Stop on a line

Put the caret on a line of your code and press <kbd>F9</kbd> (<kbd>F5</kbd>) to
add a breakpoint; press it again to remove it. Run the app. When it reaches the
line it stops, and the **Run and Debug** panel shows the call stack and the
local variables.

## Step through the code

| To | Shortcut |
|---|---|
| Run to the next line, over any call | <kbd>F10</kbd> (<kbd>F8</kbd>) |
| Go into the call on this line | <kbd>F11</kbd> (<kbd>F7</kbd>) |
| Run until the current function returns | <kbd>Shift</kbd>+<kbd>F11</kbd> (<kbd>Shift</kbd>+<kbd>F8</kbd>) |
| Carry on to the next breakpoint | <kbd>F5</kbd> (<kbd>F9</kbd>) |
| Stop where it is, now | <kbd>F6</kbd> |
| End the program | <kbd>Shift</kbd>+<kbd>F5</kbd> (<kbd>Ctrl</kbd>+<kbd>F2</kbd>) |

## Watch a value

Select an expression in the editor, or put the caret on a word, and use
**Add Watch** (<kbd>Ctrl</kbd>+<kbd>F5</kbd> in the Classic keymap). The value
is shown in the **Run and Debug** panel each time the program stops.

## Give the program to someone else

What a run leaves in `target` works only on the computer that built it. Choose
**Project ▸ Publish for Other Computers**: the program goes to
`dist/<name>`, with its fonts and the licences of what it is made of. Copy that
folder to another computer and open the program there; nothing else is needed.

A SQLite file of the project that a **Connection** names, such as
`sqlite:contacts.db`, goes with the program, **with the rows it has now**: take
out of it what is not for others. The setup program writes it only the first
time. A new version keeps the rows of the person, and so does an uninstall.

On Windows a setup program is made too, beside the folder, when
[Inno Setup 6](https://jrsoftware.org/isinfo.php) is installed. Without it you
find its script there, ready to be compiled.

All the commands are listed in [Menus and commands](../reference/commands.md).
