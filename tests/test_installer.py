import os
import subprocess
import tempfile
import unittest
from pathlib import Path


class InstallerTests(unittest.TestCase):
    def test_install_and_launcher_in_isolated_home(self) -> None:
        root = Path(__file__).resolve().parent.parent
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            home = base / "home with space"
            data_home = base / "data with space"
            config_home = base / "config with space"
            runtime_dir = base / "runtime with space"
            output_dir = base / "output"
            fake_bin = base / "fake bin"
            for directory in (home, runtime_dir, output_dir, fake_bin):
                directory.mkdir(parents=True)

            commands = {
                "quickshell": '#!/usr/bin/env bash\nprintf \'%s\\n\' "$@" > "$TEST_OUTPUT/quickshell.args"\n',
                "hyprctl": "#!/usr/bin/env bash\nexit 0\n",
                "hyprpaper": "#!/usr/bin/env bash\nexit 0\n",
            }
            for name, content in commands.items():
                path = fake_bin / name
                path.write_text(content, encoding="utf-8")
                path.chmod(0o755)

            env = os.environ.copy()
            env.update({
                "HOME": str(home),
                "XDG_DATA_HOME": str(data_home),
                "XDG_CONFIG_HOME": str(config_home),
                "XDG_RUNTIME_DIR": str(runtime_dir),
                "TEST_OUTPUT": str(output_dir),
                "HYPRLAND_INSTANCE_SIGNATURE": "installer-test",
                "PATH": str(fake_bin) + os.pathsep + env["PATH"],
            })

            install = subprocess.run(
                [str(root / "scripts/install.sh")],
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(install.returncode, 0, install.stderr)

            target = data_home / "aero-on-linux"
            launcher = home / ".local/bin/aero-on-linux"
            include = config_home / "hypr/aero-on-linux.conf"
            self.assertTrue((target / "shell/shell.qml").is_file())
            self.assertTrue((target / "assets/aero-wallpaper.png").is_file())
            self.assertTrue(os.access(launcher, os.X_OK))
            self.assertEqual(include.read_text(encoding="utf-8"), f"source = {target}/hyprland/aero.conf\n")
            self.assertFalse((config_home / "hypr/hyprland.conf").exists())

            launch = subprocess.run(
                [str(launcher)],
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(launch.returncode, 0, launch.stderr)
            arguments = (output_dir / "quickshell.args").read_text(encoding="utf-8").splitlines()
            self.assertEqual(arguments, ["--path", str(target / "shell")])

            hyprpaper_config = runtime_dir / f"aero-on-linux-{os.getuid()}/hyprpaper.conf"
            config_text = hyprpaper_config.read_text(encoding="utf-8")
            self.assertIn(f"preload = {target}/assets/aero-wallpaper.png\n", config_text)
            self.assertIn(f"wallpaper = ,{target}/assets/aero-wallpaper.png\n", config_text)


if __name__ == "__main__":
    unittest.main()
