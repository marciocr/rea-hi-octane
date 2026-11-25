//! Pure, host-testable launch plan: turns [`Settings`] and a detected
//! [`SourceKind`] into the exact `dosbox-staging.conf`, Miles Sound System
//! `DIG.INI` / `MDI.INI`, and DOSBox Staging arguments.

use std::path::Path;

use rea_launcher::cfg::Resolution;

use crate::config::{Cycles, Music, Picture, Settings, Shader};
use crate::edition::SourceKind;

/// Everything the launcher writes and passes to `dosbox-staging` for one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub dosbox_conf: String,
    pub dig_ini: String,
    pub mdi_ini: String,
    pub args: Vec<String>,
    pub svga_patch: bool,
}

/// Builds the deterministic launch [`Plan`] for `settings`, `source`, and
/// `runtime_dir`.
pub fn plan(
    settings: &Settings,
    screen: Option<(u32, u32)>,
    source: &SourceKind,
    runtime_dir: &Path,
) -> Plan {
    let pic = settings.picture(screen);
    let svga_patch = pic.svga.unwrap_or(true);
    let dosbox_conf = render_dosbox_conf(&pic, source, runtime_dir, svga_patch);
    let dig_ini = render_dig_ini();
    let mdi_ini = render_mdi_ini(pic.music.unwrap_or(Music::Opl3));
    let conf_path = runtime_dir.join("dosbox-staging.conf");
    let args = vec![
        "-conf".to_owned(),
        conf_path.display().to_string(),
        "-noprimaryconf".to_owned(),
        "-nolocalconf".to_owned(),
        "-exit".to_owned(),
    ];
    Plan {
        dosbox_conf,
        dig_ini,
        mdi_ini,
        args,
        svga_patch,
    }
}

fn render_dosbox_conf(
    pic: &Picture,
    source: &SourceKind,
    runtime_dir: &Path,
    svga_patch: bool,
) -> String {
    let (fullscreen, windowresolution) = match pic.resolution {
        Some(Resolution::Size(w, h)) => ("false", format!("{w}x{h}")),
        Some(Resolution::Fullscreen) => ("true", "desktop".to_owned()),
        Some(Resolution::Original) | None => ("false", "default".to_owned()),
    };
    let vsync = if pic.vsync.unwrap_or(true) {
        "on"
    } else {
        "off"
    };
    let aspect = if pic.aspect.unwrap_or(true) {
        "true"
    } else {
        "false"
    };
    let glshader = pic.shader.unwrap_or(Shader::Crt).dosbox_glshader();
    let cycles = pic.cycles.unwrap_or(Cycles::Fixed75k).dosbox_cycles();
    let mididevice = match pic.music.unwrap_or(Music::Opl3) {
        Music::Midi => "fluidsynth",
        Music::Opl3 | Music::Off => "none",
    };
    let joysticktype = if pic.controller.unwrap_or(true) {
        "auto"
    } else {
        "none"
    };

    let c_drive = runtime_dir.join("c_drive");
    let mount_d = match source {
        SourceKind::Iso(iso) => format!("imgmount d \"{}\" -t iso", iso.display()),
        SourceKind::Folder(dir) => format!("mount d \"{}\" -t cdrom", dir.display()),
    };
    let launch_lines = if svga_patch {
        "set PATH=D:\\;Z:\\\nd:\nc:\\hioctane.cd\\hioctane.exe\nexit"
    } else {
        "d:\ncall hioctane.bat\nexit"
    };

    format!(
        "[sdl]\n\
         fullscreen = {fullscreen}\n\
         window_size = {windowresolution}\n\
         output = opengl\n\
         vsync = {vsync}\n\
         \n\
         [dosbox]\n\
         machine = svga_s3\n\
         memsize = 16\n\
         \n\
         [render]\n\
         aspect = {aspect}\n\
         shader = {glshader}\n\
         \n\
         [cpu]\n\
         core = dynamic\n\
         cputype = pentium_mmx\n\
         cpu_cycles = {cycles}\n\
         cpu_cycles_protected = {cycles}\n\
         \n\
         [mixer]\n\
         rate = 44100\n\
         \n\
         [midi]\n\
         mididevice = {mididevice}\n\
         \n\
         [sblaster]\n\
         sbtype = sb16\n\
         sbbase = 220\n\
         irq = 7\n\
         dma = 1\n\
         hdma = 5\n\
         \n\
         [joystick]\n\
         joysticktype = {joysticktype}\n\
         \n\
         [autoexec]\n\
         mount c \"{}\"\n\
         {mount_d}\n\
         {launch_lines}\n",
        c_drive.display()
    )
}

/// Miles Sound System `C:\HIOCTANE.CD\SOUND\DIG.INI` (CRLF).
fn render_dig_ini() -> String {
    [
        "DEVICE      Creative Labs Sound Blaster 16 or AWE32",
        "DRIVER      SB16.DIG",
        "IO_ADDR     220h",
        "IRQ         7",
        "DMA_8_BIT   1",
        "DMA_16_BIT  5",
        "",
    ]
    .join("\r\n")
}

/// Miles Sound System `C:\HIOCTANE.CD\SOUND\MDI.INI` (CRLF).
fn render_mdi_ini(music: Music) -> String {
    let lines = match music {
        Music::Midi => [
            "DEVICE      Roland MPU-401 or 100% compatible",
            "DRIVER      MPU401.MDI",
            "IO_ADDR     330h",
            "IRQ         -1",
            "DMA_8_BIT   -1",
            "DMA_16_BIT  -1",
            "",
        ],
        Music::Opl3 => [
            "DEVICE      Creative Labs Sound Blaster 16 or AWE32",
            "DRIVER      OPL3.MDI",
            "IO_ADDR     388h",
            "IRQ         -1",
            "DMA_8_BIT   -1",
            "DMA_16_BIT  -1",
            "",
        ],
        Music::Off => [
            "DEVICE      None",
            "DRIVER      None",
            "IO_ADDR     -1",
            "IRQ         -1",
            "DMA_8_BIT   -1",
            "DMA_16_BIT  -1",
            "",
        ],
    };
    lines.join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Look;
    use std::path::PathBuf;

    #[test]
    fn recommended_look_generates_opl3_and_crt_shader() {
        let settings = Settings {
            look: Some(Look::Recommended),
            ..Settings::default()
        };
        let p = plan(
            &settings,
            Some((1920, 1080)),
            &SourceKind::Iso(PathBuf::from("/games/Hi-Octane.iso")),
            Path::new("/tmp/rt"),
        );
        assert!(p.svga_patch);
        assert!(p.dosbox_conf.contains("window_size = 1920x1080\n"));
        assert!(p.dosbox_conf.contains("shader = scaler/xbr-lv2-3d\n"));
        assert!(p.dosbox_conf.contains("cpu_cycles = 75000\n"));
        assert!(p.dosbox_conf.contains("cpu_cycles_protected = 75000\n"));
        assert!(p.dosbox_conf.contains("mididevice = none\n"));
        assert!(
            p.dosbox_conf
                .contains("imgmount d \"/games/Hi-Octane.iso\" -t iso\n")
        );
        assert!(
            p.dosbox_conf
                .contains("set PATH=D:\\;Z:\\\nd:\nc:\\hioctane.cd\\hioctane.exe\nexit\n")
        );
        assert!(p.mdi_ini.contains("DRIVER      OPL3.MDI\r\n"));
        assert!(p.dig_ini.contains("DRIVER      SB16.DIG\r\n"));
    }

    #[test]
    fn midi_option_generates_fluidsynth_and_mpu401() {
        let settings = Settings {
            music: Some(Music::Midi),
            ..Settings::default()
        };
        let p = plan(
            &settings,
            None,
            &SourceKind::Iso(PathBuf::from("/games/Hi-Octane.iso")),
            Path::new("/tmp/rt"),
        );
        assert!(p.dosbox_conf.contains("mididevice = fluidsynth\n"));
        assert!(p.mdi_ini.contains("DRIVER      MPU401.MDI\r\n"));
    }

    #[test]
    fn original_look_uses_opl3_and_unfiltered_15k_cycles() {
        let settings = Settings {
            look: Some(Look::Original),
            ..Settings::default()
        };
        let p = plan(
            &settings,
            Some((1920, 1080)),
            &SourceKind::Folder(PathBuf::from("/games/Hi-Octane")),
            Path::new("/tmp/rt"),
        );
        assert!(!p.svga_patch);
        assert!(p.dosbox_conf.contains("window_size = default\n"));
        assert!(p.dosbox_conf.contains("shader = nearest\n"));
        assert!(p.dosbox_conf.contains("core = dynamic\n"));
        assert!(p.dosbox_conf.contains("cpu_cycles = 15000\n"));
        assert!(p.dosbox_conf.contains("cpu_cycles_protected = 15000\n"));
        assert!(p.dosbox_conf.contains("mididevice = none\n"));
        assert!(p.dosbox_conf.contains("vsync = off\n"));
        assert!(
            p.dosbox_conf
                .contains("mount d \"/games/Hi-Octane\" -t cdrom\n")
        );
        assert!(p.dosbox_conf.contains("call hioctane.bat\nexit\n"));
        assert!(p.mdi_ini.contains("DRIVER      OPL3.MDI\r\n"));
    }

    #[test]
    fn xbr3d_and_80k_cycles_generate_smooth_svga_config() {
        let settings = Settings {
            shader: Some(Shader::Xbr3d),
            cycles: Some(Cycles::Fixed80k),
            ..Settings::default()
        };
        let p = plan(
            &settings,
            None,
            &SourceKind::Iso(PathBuf::from("/games/Hi-Octane.iso")),
            Path::new("/tmp/rt"),
        );
        assert!(p.dosbox_conf.contains("shader = scaler/xbr-lv2-3d\n"));
        assert!(p.dosbox_conf.contains("core = dynamic\n"));
        assert!(p.dosbox_conf.contains("cpu_cycles = 80000\n"));
        assert!(p.dosbox_conf.contains("cpu_cycles_protected = 80000\n"));
        assert!(
            p.dosbox_conf
                .contains("c:\\hioctane.cd\\hioctane.exe\nexit\n")
        );
    }

    #[test]
    fn hostile_paths_with_spaces_apostrophes_and_accents_are_quoted() {
        let settings = Settings::default();
        let iso = PathBuf::from("/home/José/Jogos d'Ação/Hi-Octane (1995)[!].iso");
        let rt = PathBuf::from("/home/José/Jogos d'Ação/rt");
        let p = plan(&settings, None, &SourceKind::Iso(iso), &rt);
        assert!(
            p.dosbox_conf
                .contains("mount c \"/home/José/Jogos d'Ação/rt/c_drive\"")
        );
        assert!(
            p.dosbox_conf
                .contains("imgmount d \"/home/José/Jogos d'Ação/Hi-Octane (1995)[!].iso\" -t iso")
        );
    }
}
