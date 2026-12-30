//! The count on the graphics card, with CUDA.
//!
//! The program starts on any computer. It asks for the driver of the card first, and without
//! one it says so instead of stopping.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use cudarc::driver::{
    CudaContext, CudaFunction, CudaStream, DeviceRepr, LaunchConfig, PushKernelArg,
};
use cudarc::nvrtc::{CompileError, CompileOptions, Ptx, compile_ptx_with_opts};

use super::View;

/// What the card runs, as you wrote it.
const SOURCE: &str = include_str!("kernel.cu");
/// The same, already translated for the driver. It is what runs on a computer that has the
/// card and not the CUDA Toolkit.
const TRANSLATED: &str = include_str!("kernel.ptx");

/// One side of the square of points each group of threads takes.
const GROUP: u32 = 16;

// SAFETY: `View` is `repr(C)`, holds only numbers, and `kernel.cu` declares the same fields in
// the same order.
unsafe impl DeviceRepr for View {}

/// A graphics card ready to count.
pub struct Card {
    pub name: String,
    /// Whether it runs `kernel.cu` as it is now, or the translation that came with it.
    pub from_source: bool,
    stream: Arc<CudaStream>,
    mandelbrot: CudaFunction,
}

impl Card {
    /// The first card of the computer, or `None` where there is none.
    ///
    /// # Errors
    ///
    /// Why the card that is there cannot be used, in words for the screen.
    pub fn open() -> Result<Option<Self>, String> {
        // SAFETY: it only tries to load the library of the driver.
        if !unsafe { cudarc::driver::sys::is_culib_present() } {
            return Ok(None);
        }
        if CudaContext::device_count().map_or(true, |cards| cards == 0) {
            return Ok(None);
        }
        let context =
            CudaContext::new(0).map_err(|why| format!("The card did not answer: {why}"))?;
        let (ptx, from_source) = translate()?;
        let module = context
            .load_module(ptx)
            .map_err(|why| format!("The card refused the kernel: {why}"))?;
        let mandelbrot = module
            .load_function("mandelbrot")
            .map_err(|why| format!("There is no kernel `mandelbrot`: {why}"))?;
        let card = Card {
            name: context.name().unwrap_or_else(|_| "NVIDIA card".into()),
            from_source,
            stream: context.default_stream(),
            mandelbrot,
        };
        // The first count also gets the card ready. It is done here, with a picture of one
        // point, so that no picture on the screen pays for it.
        card.count(View::whole(1, 1, 1))?;
        Ok(Some(card))
    }

    /// How many turns each point takes to escape, line by line.
    ///
    /// # Errors
    ///
    /// What the driver answered.
    pub fn count(&self, view: View) -> Result<Vec<u32>, String> {
        self.run(view)
            .map_err(|why| format!("The card stopped: {why}"))
    }

    fn run(&self, view: View) -> Result<Vec<u32>, cudarc::driver::DriverError> {
        if view.points() == 0 {
            return Ok(Vec::new());
        }
        // The card has a memory of its own: the answer is written there, and then copied.
        let mut turns = self.stream.alloc_zeros::<u32>(view.points())?;
        let groups = LaunchConfig {
            grid_dim: (view.width.div_ceil(GROUP), view.height.div_ceil(GROUP), 1),
            block_dim: (GROUP, GROUP, 1),
            shared_mem_bytes: 0,
        };
        let mut launch = self.stream.launch_builder(&self.mandelbrot);
        launch.arg(&view).arg(&mut turns);
        // SAFETY: the arguments are the ones `kernel.cu` declares, in its order, and it writes
        // one number for each point of `view`, which is what `turns` has room for.
        unsafe { launch.launch(groups) }?;
        self.stream.clone_dtoh(&turns)
    }
}

/// `kernel.cu` in the language of the driver, and whether it was translated now. With the CUDA
/// Toolkit installed, a change in the file is seen the next time the program runs.
fn translate() -> Result<(Ptx, bool), String> {
    if !has_compiler() {
        return Ok((Ptx::from_src(TRANSLATED), false));
    }
    let options = CompileOptions {
        // Rust rounds after each operation, and so does the card with this: the numbers of
        // the two are the same.
        fmad: Some(false),
        name: Some("kernel.cu".into()),
        ..CompileOptions::default()
    };
    compile_ptx_with_opts(SOURCE, options)
        .map(|ptx| (ptx, true))
        .map_err(|why| match why {
            CompileError::CompileError { log, .. } => log.to_string_lossy().into_owned(),
            other => format!("kernel.cu was not translated: {other}"),
        })
}

/// Whether the compiler of the CUDA Toolkit is here. On Windows it is in a folder of the
/// Toolkit where programs do not look: it is loaded from there, once, and stays.
fn has_compiler() -> bool {
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let toolkit = std::env::var_os("CUDA_PATH").unwrap_or_default();
        let folder = Path::new(&toolkit).join("bin").join("x64");
        for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            if file.file_name().to_string_lossy().starts_with("nvrtc") {
                // SAFETY: it is NVIDIA's library, which only prepares itself when it loads.
                std::mem::forget(unsafe { libloading::Library::new(file.path()) });
            }
        }
        // SAFETY: it only tries to load the library of the compiler.
        unsafe { cudarc::nvrtc::sys::is_culib_present() }
    })
}
