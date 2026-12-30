# Use the graphics card with CUDA

**New Project > Examples > GPU with CUDA** creates a program that draws the Mandelbrot
figure twice: with all the cores of the processor, and with an NVIDIA card. It compares the
two point by point and shows the time each one took.

## What the computer needs

| The computer has | What the program does |
|---|---|
| An NVIDIA card and the CUDA Toolkit | Translates `kernel.cu` each time it starts, and runs it |
| An NVIDIA card and its driver only | Runs `kernel.ptx`, the translation that comes with it |
| No NVIDIA card | Says so, and draws with the processor |

The project builds on all of them: the libraries of NVIDIA are looked for when the program
runs.

## Try it

1. Run the project in **Release**. In Debug the Rust code is slower, and the comparison
   favours the card.
2. Click the picture to go closer, and use the right button to go away.
3. Give each point more turns: the more work there is, the further ahead the card gets.
4. Press **Dive in** with one and then with the other.

## Read it

The two counts are in `src/form_main/compute/`, with no screen in them:

| File | What it holds |
|---|---|
| `processor.rs` | The count in plain Rust, its lines shared among the cores |
| `kernel.cu` | The same count as the card runs it, one point for each of its threads |
| `card.rs` | Opening the card, sending it the work and bringing the answer back |

`lab.rs` chooses who counts, takes the times and gives the colours. `view.rs` is the screen.

## Change what the card runs

Change `kernel.cu` and run again. A mistake in it shows on the screen, with its line.

A new argument goes in two places, in the same order: the kernel, and the `launch.arg(..)`
calls of `card.rs`. A `struct` that goes to the card needs `#[repr(C)]` and the same fields
on both sides.

When the kernel is ready, translate it for the computers without the Toolkit. In the folder
`src/form_main/compute`, on Windows from the **x64 Native Tools Command Prompt** of Visual
Studio:

```text
nvcc -ptx --fmad=false kernel.cu -o kernel.ptx
```

`--fmad=false` makes the card round after each operation, as Rust does. Without it the card
is a little faster, and some points are not the same.
