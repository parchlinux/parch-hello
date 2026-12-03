// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AAGPL-3.0-or-later

use console::{Term, style};
use dialoguer::{Select, theme::ColorfulTheme};

pub fn which(bin: &str) -> bool {
    std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {bin} >/dev/null 2>&1"))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn reset_gnome_user_settings_cmd() -> String {
    [
        "if command -v getent >/dev/null 2>&1 && command -v dbus-run-session >/dev/null 2>&1; then",
        "getent passwd | while IFS=: read -r user _ uid _ _ home _; do",
        r#"{ [ "$uid" -ge 1000 ] 2>/dev/null || [ "$user" = gdm ] || [ "$user" = gdm3 ] || [ "$user" = Debian-gdm ]; } || continue;"#,
        r#"[ -d "$home" ] || continue;"#,
        r#"dconf_profile="";"#,
        r#"case "$user" in gdm|gdm3|Debian-gdm) dconf_profile="DCONF_PROFILE=gdm" ;; esac;"#,
        r#"sudo -u "$user" env HOME="$home" $dconf_profile dbus-run-session sh -c 'EXT_ID="parch-hello@parchlinux.com";"#,
        "if command -v gsettings >/dev/null 2>&1; then",
        "current=$(gsettings get org.gnome.shell enabled-extensions 2>/dev/null || true);",
        r#"case "$current" in *"$EXT_ID"*)"#,
        r#"next=$(printf "%s" "$current" | sed "s/\047$EXT_ID\047, //; s/, \047$EXT_ID\047//; s/\047$EXT_ID\047//");"#,
        r#"gsettings set org.gnome.shell enabled-extensions "$next" 2>/dev/null || true;;"#,
        "esac;",
        "gsettings reset-recursively org.gnome.shell.extensions.parch-hello 2>/dev/null || true;",
        "fi;",
        "if command -v dconf >/dev/null 2>&1; then",
        "dconf reset -f /org/gnome/shell/extensions/parch-hello/ 2>/dev/null || true;",
        "fi' || true;",
        "done; fi",
    ]
    .join(" ")
}

fn reset_cinnamon_user_settings_cmd() -> String {
    [
        "if command -v getent >/dev/null 2>&1; then",
        "getent passwd | while IFS=: read -r user _ uid _ _ home _; do",
        r#"[ "$uid" -ge 1000 ] 2>/dev/null || continue;"#,
        r#"[ -d "$home" ] || continue;"#,
        r#"sudo -u "$user" rm -rf -- "$home/.config/cinnamon/spices/parch-hello@parchlinux.com" "$home/.cinnamon/configs/parch-hello@parchlinux.com" "$home/.local/share/cinnamon/extensions/parch-hello@parchlinux.com";"#,
        "command -v dbus-run-session >/dev/null 2>&1 || continue;",
        r#"sudo -u "$user" env HOME="$home" dbus-run-session sh -c 'EXT_ID="parch-hello@parchlinux.com";"#,
        "command -v gsettings >/dev/null 2>&1 || exit 0;",
        "current=$(gsettings get org.cinnamon enabled-extensions 2>/dev/null) || exit 0;",
        r#"case "$current" in *"$EXT_ID"*)"#,
        r#"next=$(printf "%s" "$current" | sed "s/\047$EXT_ID\047, //; s/, \047$EXT_ID\047//; s/\047$EXT_ID\047//");"#,
        r#"gsettings set org.cinnamon enabled-extensions "$next" 2>/dev/null || true;;"#,
        "esac' || true;",
        "done; fi",
    ]
    .join(" ")
}

fn remove_gdm_dconf_overrides_cmd() -> String {
    [
        "sudo rm -f /etc/dconf/db/gdm.d/*parch-hello* &&",
        "if command -v dconf >/dev/null 2>&1; then",
        "sudo dconf update >/dev/null 2>&1 || true;",
        "fi",
    ]
    .join(" ")
}

fn restore_authselect_cmd() -> String {
    [
        "current=$(sudo authselect current 2>/dev/null || true);",
        r#"case "$(printf '%s\n' "$current" | sed -n 's/^Profile ID:[[:space:]]*//p')" in"#,
        "parch-hello|custom/parch-hello)",
        r#"profile=""; features="";"#,
        "if [ -f /etc/parch-hello/authselect.previous ]; then",
        r#"profile=$(sudo sed -n 's/^Profile ID:[[:space:]]*//p' /etc/parch-hello/authselect.previous);"#,
        r#"features=$(sudo sed -n 's/^- //p' /etc/parch-hello/authselect.previous | tr '\n' ' ');"#,
        "fi;",
        r#"if [ -z "$profile" ]; then"#,
        r#"if sudo authselect list 2>/dev/null | grep -q '^- local[[:space:]]'; then profile=local; else profile=sssd; fi;"#,
        r#"features=$(printf '%s\n' "$current" | sed -n 's/^- //p' | grep -v -e '^with-face' -e '^with-silent-lastlog$' | tr '\n' ' ');"#,
        "fi;",
        r#"sudo authselect select "$profile" $features --force 2>/dev/null ||"#,
        r#"sudo authselect select "$profile" --force 2>/dev/null || true;;"#,
        "esac",
    ]
    .join(" ")
}

fn refresh_gnome_system_settings_cmd() -> String {
    [
        "if command -v dconf >/dev/null 2>&1; then",
        "sudo dconf update >/dev/null 2>&1 || true;",
        "fi;",
        "if command -v glib-compile-schemas >/dev/null 2>&1; then",
        "sudo glib-compile-schemas /usr/share/glib-2.0/schemas >/dev/null 2>&1 || true;",
        "fi",
    ]
    .join(" ")
}

fn remove_unmanaged_install_artifacts_cmd() -> String {
    [
        r#"owned_by_pkg() {
          p=$1;
          if command -v pacman >/dev/null 2>&1; then pacman -Qo "$p" >/dev/null 2>&1 && return 0; fi;
          if command -v dpkg-query >/dev/null 2>&1; then dpkg-query -S "$p" >/dev/null 2>&1 && return 0; fi;
          if command -v rpm >/dev/null 2>&1; then rpm -qf "$p" >/dev/null 2>&1 && return 0; fi;
          return 1;
        };
        remove_if_unmanaged() {
          p=$1;
          [ -e "$p" ] || [ -L "$p" ] || return 0;
          if [ -L "$p" ] || ! owned_by_pkg "$p"; then
            sudo rm -rf "$p";
          fi;
        };
        for p in \
          /usr/bin/parch-hello /usr/bin/parch-hellod /usr/bin/parch-hello-gui \
          /usr/local/bin/parch-hello /usr/local/bin/parch-hellod /usr/local/bin/parch-hello-gui \
          /usr/lib/security/pam_parch_hello.so /usr/lib/security/pam_parch_hello_grosshack.so \
          /usr/lib64/security/pam_parch_hello.so /usr/lib64/security/pam_parch_hello_grosshack.so \
          /usr/share/glib-2.0/schemas/org.gnome.shell.extensions.parch-hello.gschema.xml \
          /usr/share/polkit-1/actions/com.parchlinux.hello.policy \
          /usr/share/gnome-shell/extensions/parch-hello@parchlinux.com/extension.js \
          /usr/share/gnome-shell/extensions/parch-hello@parchlinux.com/metadata.json \
          /usr/share/gnome-shell/extensions/parch-hello@parchlinux.com/prefs.js
        do remove_if_unmanaged "$p"; done;
        for p in /lib/*/security/pam_parch_hello.so /lib/*/security/pam_parch_hello_grosshack.so /usr/lib/*/security/pam_parch_hello.so /usr/lib/*/security/pam_parch_hello_grosshack.so; do
          [ -e "$p" ] || [ -L "$p" ] || continue;
          remove_if_unmanaged "$p";
        done;
        for p in /usr/share/gnome-shell/extensions/parch-hello@parchlinux.com/locale/*/LC_MESSAGES/parch-hello@parchlinux.com.mo /usr/share/locale/*/LC_MESSAGES/parch-hello@parchlinux.com.mo; do
          [ -e "$p" ] || [ -L "$p" ] || continue;
          remove_if_unmanaged "$p";
        done;
        sudo find /usr/share/gnome-shell/extensions/parch-hello@parchlinux.com/locale -depth -type d -empty -delete 2>/dev/null || true;
        sudo rmdir /usr/share/gnome-shell/extensions/parch-hello@parchlinux.com 2>/dev/null || true;
        sudo rm -rf /etc/systemd/system/parch-hellod.service.d;
        sudo rm -rf /usr/local/share/parch-hello-dev;
        sudo systemctl daemon-reload >/dev/null 2>&1 || true;
        if command -v glib-compile-schemas >/dev/null 2>&1; then sudo glib-compile-schemas /usr/share/glib-2.0/schemas >/dev/null 2>&1 || true; fi"#,
    ]
    .join(" ")
}

fn remove_arch_pam_configuration_cmd() -> String {
    [
        "for flag in /etc/parch-hello/pam-arch.configured /etc/parch-hello/pam-arch.dev-configured; do",
        r#"[ -f "$flag" ] || continue;"#,
        r#"while IFS= read -r f; do"#,
        r#"[ -f "$f" ] || continue;"#,
        r#"sudo sed -i '/pam_parch_hello/d' "$f" || true;"#,
        "done < \"$flag\";",
        "done;",
        "sudo sed -i '/pam_parch_hello/d' /etc/pam.d/sudo 2>/dev/null || true;",
        "for flag in /etc/parch-hello/pam-arch.polkit-configured /etc/parch-hello/pam-arch.polkit-dev-configured; do",
        r#"[ -f "$flag" ] || continue;"#,
        r#"while IFS= read -r f; do"#,
        r#"sudo rm -f "$f" || true;"#,
        "done < \"$flag\";",
        r#"sudo rm -f "$flag" || true;"#,
        "done",
    ]
    .join(" ")
}

fn remove_rpm_ostree_packages_cmd() -> String {
    // Missing layers are harmless, but transaction failures must stop removal.
    "sudo rpm-ostree uninstall --idempotent parch-hello-omarchy parch-hello parch-hello-gui parch-hello-gnome-extension parch-hello-cinnamon-extension parch-hello-hyprlock parch-hello-kde"
        .into()
}

fn remove_pacman_packages_cmd() -> String {
    // AUR builds split off `-debug` packages; remove those first since they can
    // depend on the base package.
    "for base in parch-hello-omarchy-bin parch-hello-omarchy parch-hello parch-hello-gui parch-hello-gnome-extension parch-hello-cinnamon-extension parch-hello-hyprlock parch-hello-kde \
      parch-hello-bin parch-hello-gui-bin parch-hello-gnome-extension-bin parch-hello-cinnamon-extension-bin parch-hello-hyprlock-bin parch-hello-kde-bin; do \
      for pkg in \"$base-debug\" \"$base\"; do \
      if pacman -Q \"$pkg\" >/dev/null 2>&1; then \
      sudo pacman -Rns --noconfirm \"$pkg\" || exit $?; \
      fi; \
      done; \
      done"
        .into()
}

fn remove_installed_packages_cmd(query: &str, remove: &str) -> String {
    format!(
        "packages=''; for pkg in parch-hello-omarchy parch-hello parch-hello-gui parch-hello-gnome-extension parch-hello-cinnamon-extension parch-hello-hyprlock parch-hello-kde; do if {query}; then packages=\"$packages $pkg\"; fi; done; if [ -n \"$packages\" ]; then {remove} $packages; fi"
    )
}

fn remove_zypper_packages_cmd() -> String {
    remove_installed_packages_cmd(
        "rpm -q \"$pkg\" >/dev/null 2>&1",
        "sudo zypper --non-interactive remove --no-confirm",
    )
}

fn remove_suse_pam_configuration_cmd() -> String {
    // Remove both managed PAM modes independently.
    "if command -v pam-config >/dev/null 2>&1; then \
      sudo pam-config --delete --parch-hello 2>/dev/null || true; \
      sudo pam-config --delete --parch-hello_grosshack 2>/dev/null || true; \
      sudo pam-config --update 2>/dev/null || true; \
      fi"
    .into()
}

const PARCH_REPO_KEY_FINGERPRINT: &str = "505AC1C71AFEDBD5555235F6CB4FA24E5C1C7C98";

// RPM key package versions use the final eight fingerprint characters.
fn remove_zypper_repo_and_key_cmd() -> String {
    // Match only the RPM key package derived from the Parch GNU/Linux fingerprint.
    let key_id = PARCH_REPO_KEY_FINGERPRINT
        .get(PARCH_REPO_KEY_FINGERPRINT.len() - 8..)
        .expect("Parch GNU/Linux fingerprint must contain a key ID")
        .to_ascii_lowercase();
    format!(
        "sudo rm -f /etc/zypp/repos.d/parch-hello.repo \\
          /etc/pki/rpm-gpg/RPM-GPG-KEY-parch-hello; \\
          if command -v rpm >/dev/null 2>&1; then \\
            rpm -qa 'gpg-pubkey*' --qf '%{{NAME}}-%{{VERSION}}-%{{RELEASE}}\\n' 2>/dev/null | \\
            while IFS= read -r key_package; do \\
              case \"$key_package\" in \\
                gpg-pubkey-{key_id}-*) sudo rpm -e \"$key_package\" 2>/dev/null || true ;; \\
              esac; \\
            done; \\
          fi"
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PackageManager {
    Apt,
    Zypper,
    Dnf,
    RpmOstree,
    Pacman,
}

fn append_package_manager_uninstall_steps(
    plan: &mut Vec<(&'static str, String)>,
    package_manager: PackageManager,
) {
    match package_manager {
        PackageManager::Apt => {
            plan.push((
                "Remove apt packages",
                remove_installed_packages_cmd("dpkg-query -W -f='${db:Status-Status}' \"$pkg\" 2>/dev/null | grep -qx installed", "sudo apt-get remove --purge -y"),
            ));
            plan.push((
                "Remove apt repo + keyring",
                "sudo rm -f /etc/apt/sources.list.d/parch-hello.list \\
                  /usr/share/keyrings/parch-hello-archive-keyring.gpg && \\
                  sudo apt-get update 2>/dev/null || true"
                    .into(),
            ));
        }
        // Prefer Tumbleweed's native package manager.
        PackageManager::Zypper => {
            plan.push((
                "Remove openSUSE PAM configuration",
                remove_suse_pam_configuration_cmd(),
            ));
            plan.push(("Remove zypper packages", remove_zypper_packages_cmd()));
            plan.push(("Remove zypper repo + key", remove_zypper_repo_and_key_cmd()));
        }
        PackageManager::Dnf => {
            plan.push((
                "Remove dnf packages",
                remove_installed_packages_cmd(
                    "rpm -q \"$pkg\" >/dev/null 2>&1",
                    "sudo dnf remove -y",
                ),
            ));
            plan.push((
                "Remove dnf repo",
                "sudo rm -f /etc/yum.repos.d/parch-hello.repo /etc/pki/rpm-gpg/RPM-GPG-KEY-parch-hello"
                    .into(),
            ));
        }
        PackageManager::RpmOstree => {
            plan.push(("Remove layered packages", remove_rpm_ostree_packages_cmd()));
            plan.push((
                "Remove dnf repo",
                "sudo rm -f /etc/yum.repos.d/parch-hello.repo /etc/pki/rpm-gpg/RPM-GPG-KEY-parch-hello \
                  /etc/systemd/system/parch-hello-finish-install.service \
                  /etc/systemd/system/multi-user.target.wants/parch-hello-finish-install.service \
                  /etc/systemd/system/multi-user.target.wants/parch-hellod.service"
                    .into(),
            ));
            plan.push((
                "Reboot to finalize removal",
                "echo 'Layered package removal takes effect after the next reboot.'".into(),
            ));
        }
        PackageManager::Pacman => {
            plan.push(("Remove pacman packages", remove_pacman_packages_cmd()));
            plan.push((
                "Remove old pacman repo entry",
                "sudo sed -i '/^\\[parch-hello\\]/,/^$/d' /etc/pacman.conf && \\
                  sudo rm -f /etc/pacman.d/parch-hello-mirrorlist"
                    .into(),
            ));
        }
    }
}

fn package_manager_from_availability(
    apt: bool,
    zypper: bool,
    dnf: bool,
    pacman: bool,
    rpm_ostree: bool,
) -> Option<PackageManager> {
    // Prefer zypper when optional apt or dnf tools are also installed.
    if zypper {
        Some(PackageManager::Zypper)
    } else if apt {
        Some(PackageManager::Apt)
    } else if rpm_ostree {
        Some(PackageManager::RpmOstree)
    } else if dnf {
        Some(PackageManager::Dnf)
    } else if pacman {
        Some(PackageManager::Pacman)
    } else {
        None
    }
}

fn detect_package_manager() -> Option<PackageManager> {
    package_manager_from_availability(
        which("apt-get"),
        which("zypper"),
        which("dnf"),
        which("pacman"),
        which("rpm-ostree") && std::path::Path::new("/run/ostree-booted").exists(),
    )
}

const RESTORE_OMARCHY_LOCK_STEP: &str = "Restore the stock Omarchy lock before removing Parch Hello";

fn build_uninstall_plan(keep_data: bool) -> Vec<(&'static str, String)> {
    let mut plan: Vec<(&'static str, String)> = Vec::new();

    if which("parch-hello-omarchy") {
        plan.push((RESTORE_OMARCHY_LOCK_STEP, "parch-hello-omarchy disable".into()));
    }

    if which("gnome-extensions") {
        plan.push((
            "Disable and uninstall GNOME extension (best-effort)",
            "gnome-extensions disable parch-hello@parchlinux.com 2>/dev/null || true; \
              gnome-extensions uninstall parch-hello@parchlinux.com 2>/dev/null || true"
                .into(),
        ));
    }

    plan.push((
        "Reset GNOME lock/login settings",
        reset_gnome_user_settings_cmd(),
    ));
    plan.push((
        "Remove per-user GNOME extension copies",
        "for d in /home/*/.local/share/gnome-shell/extensions /root/.local/share/gnome-shell/extensions; do \
          [ -d \"$d/parch-hello@parchlinux.com\" ] || continue; \
          owner=$(stat -c %U -- \"${d%/.local/share/gnome-shell/extensions}\") || continue; \
          sudo -u \"$owner\" rm -rf -- \"$d/parch-hello@parchlinux.com\"; \
          done"
            .into(),
    ));
    plan.push((
        "Remove the installer's one-shot GNOME enable",
        "for h in /home/* /root; do \
          [ -d \"$h\" ] || continue; \
          owner=$(stat -c %U -- \"$h\") || continue; \
          sudo -u \"$owner\" rm -f -- \"$h/.config/autostart/parch-hello-gnome-enable.desktop\" \"$h/.local/share/parch-hello/gnome-enable.sh\"; \
          done"
            .into(),
    ));
    plan.push((
        "Remove GDM dconf overrides",
        remove_gdm_dconf_overrides_cmd(),
    ));
    plan.push((
        "Disable the Cinnamon extension and remove its settings",
        reset_cinnamon_user_settings_cmd(),
    ));

    if which("pam-auth-update") {
        plan.push((
            "Remove Debian/Ubuntu PAM profile",
            "sudo pam-auth-update --package --remove parch-hello 2>/dev/null || true".into(),
        ));
    }
    if which("authselect") {
        plan.push(("Restore authselect profile", restore_authselect_cmd()));
    }

    if which("pacman") && !which("pam-auth-update") && !which("authselect") {
        plan.push((
            "Remove Arch PAM configuration",
            remove_arch_pam_configuration_cmd(),
        ));
    }

    plan.push((
        "Remove hyprlock Parch Hello PAM references",
        "for d in /home/*/.config/hypr /root/.config/hypr; do \
          f=\"$d/hyprlock.conf\"; \
          [ -f \"$f\" ] || continue; \
          owner=$(stat -c %U -- \"${d%/.config/hypr}\") || continue; \
          sudo -u \"$owner\" grep -q 'hyprlock-parch-hello' \"$f\" 2>/dev/null || continue; \
          sudo -u \"$owner\" sed --follow-symlinks -i.parch-hello-uninstall-bak \
            '/^\\s*\\(pam_\\)\\?module\\s*=\\s*hyprlock-parch-hello\\(-simultaneous\\)\\?\\s*$/d' \"$f\" \
            || echo \"  Could not edit $f; remove its hyprlock-parch-hello module line by hand.\"; \
          done"
            .into(),
    ));

    plan.push((
        "Stop and disable daemon",
        "if systemctl cat parch-hellod >/dev/null 2>&1; then sudo systemctl disable --now parch-hellod; fi"
            .into(),
    ));

    if let Some(package_manager) = detect_package_manager() {
        append_package_manager_uninstall_steps(&mut plan, package_manager);
    }

    if which("semodule") {
        plan.push((
            "Remove SELinux policy",
            "sudo semodule -r parch-hello-gdm-camera 2>/dev/null; sudo semodule -r parch-hello-greeter-keyring 2>/dev/null || true".into(),
        ));
    }

    plan.push((
        "Remove unmanaged development links/files",
        remove_unmanaged_install_artifacts_cmd(),
    ));

    plan.push((
        // parch-hellod holds decrypted face templates in memory, so its crash dumps
        // are biometric data too.
        "Remove parch-hello core dumps",
        "[ -d /var/lib/systemd/coredump ] && \
          sudo find /var/lib/systemd/coredump \\( -name 'core.parch-hellod.*' \
          -o -name 'core.parch-hello.*' -o -name 'core.parch-hello-gui.*' \\) -delete \
          2>/dev/null || true"
            .into(),
    ));
    plan.push(("Remove model cache", "sudo rm -rf /var/cache/parch-hello".into()));
    plan.push(("Remove config", "sudo rm -rf /etc/parch-hello".into()));
    if !keep_data {
        plan.push((
            "Remove enrolled face data",
            "sudo rm -rf /var/lib/parch-hello".into(),
        ));
    }

    plan.push((
        "Refresh GNOME system settings",
        refresh_gnome_system_settings_cmd(),
    ));
    plan.push(("Reload systemd", "sudo systemctl daemon-reload".into()));

    plan
}

pub fn handle_uninstall(yes: bool, keep_data: bool, dry_run: bool) -> anyhow::Result<()> {
    let term = Term::stdout();
    let plan = build_uninstall_plan(keep_data);

    term.write_line(&format!(
        "\n{}\n",
        style("Parch Hello uninstall plan").red().bold()
    ))?;
    for (i, (desc, cmd)) in plan.iter().enumerate() {
        term.write_line(&format!(
            "  {} {}\n    {}",
            style(format!("{:>2}.", i + 1)).dim(),
            style(desc).bold(),
            style(cmd).dim()
        ))?;
    }
    term.write_line("")?;

    if keep_data {
        term.write_line(&format!(
            "  {} /var/lib/parch-hello (enrolled faces) will be preserved.",
            style("i").cyan().bold()
        ))?;
    } else {
        term.write_line(&format!(
            "  {} This removes enrolled face data. Pass --keep-data to preserve it.",
            style("!").yellow().bold()
        ))?;
    }
    term.write_line("")?;

    if dry_run {
        term.write_line(&format!(
            "{} Dry run; no commands were executed.",
            style("i").cyan().bold()
        ))?;
        return Ok(());
    }

    if !yes {
        let theme = ColorfulTheme::default();
        let proceed = Select::with_theme(&theme)
            .with_prompt("Proceed with uninstall?")
            .items(["No, cancel", "Yes, uninstall Parch Hello"])
            .default(0)
            .interact()?;
        if proceed != 1 {
            term.write_line(&format!("{} Cancelled.", style("✗").red().bold()))?;
            return Ok(());
        }
    }

    execute_uninstall_plan(&term, &plan, |cmd| {
        std::process::Command::new("sh").arg("-c").arg(cmd).status()
    })?;

    term.write_line(&format!(
        "\n{} Removal steps completed. Reboot to finalize package removal and clear in-memory state. Best-effort desktop cleanup may need manual attention.",
        style("✓").green().bold()
    ))?;
    term.write_line(&format!(
        "  {} If a hyprlock.conf referenced Parch Hello, a backup ending in .parch-hello-uninstall-bak \
          was left next to it, or next to the file it links to.",
        style("i").cyan().bold()
    ))?;
    Ok(())
}

fn execute_uninstall_plan(
    term: &Term,
    plan: &[(&str, String)],
    mut run: impl FnMut(&str) -> std::io::Result<std::process::ExitStatus>,
) -> anyhow::Result<()> {
    let mut failures = Vec::new();
    for (desc, cmd) in plan {
        if !failures.is_empty()
            && matches!(
                *desc,
                "Remove model cache" | "Remove config" | "Remove enrolled face data"
            )
        {
            anyhow::bail!(
                "Removal is incomplete ({}). Stopped before deleting remaining configuration and face data. Resolve the errors above; parch-hello uninstall --dry-run shows recovery commands.",
                failures.join(", ")
            );
        }
        term.write_line(&format!("\n{} {}", style("▶").cyan().bold(), desc))?;
        let status = run(cmd);
        match status {
            Ok(s) if s.success() => {
                let outcome = if cmd.contains("|| true") {
                    "attempted (best-effort cleanup)"
                } else {
                    "done"
                };
                term.write_line(&format!("  {} {outcome}", style("✓").green()))?;
            }
            Ok(s) => {
                failures.push(*desc);
                if desc.contains("packages") || *desc == "Stop and disable daemon" {
                    anyhow::bail!(
                        "{desc} failed. Stopped before deleting remaining configuration and face data. Resolve the error above and run parch-hello uninstall again."
                    );
                }
                if *desc == RESTORE_OMARCHY_LOCK_STEP {
                    anyhow::bail!(
                        "Omarchy lock restoration failed; Parch Hello has not been removed. Run parch-hello-omarchy disable from your unlocked desktop first."
                    );
                }
                term.write_line(&format!(
                    "  {} step exited with {} (continuing)",
                    style("!").yellow(),
                    s.code().unwrap_or(-1)
                ))?;
            }
            Err(e) => {
                failures.push(*desc);
                if desc.contains("packages") || *desc == "Stop and disable daemon" {
                    anyhow::bail!(
                        "Cannot run {desc}: {e}. Stopped before deleting remaining configuration and face data."
                    );
                }
                if *desc == RESTORE_OMARCHY_LOCK_STEP {
                    anyhow::bail!(
                        "Cannot restore the Omarchy lock: {e}. Parch Hello has not been removed."
                    );
                }
                term.write_line(&format!(
                    "  {} failed to spawn: {} (continuing)",
                    style("!").yellow(),
                    e
                ))?;
            }
        }
    }

    if !failures.is_empty() {
        anyhow::bail!(
            "Removal is incomplete. Failed steps: {}. Resolve the errors above and run parch-hello uninstall again; use --dry-run to inspect recovery commands.",
            failures.join(", ")
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_has(plan: &[(&'static str, String)], label: &str) -> bool {
        plan.iter().any(|(candidate, _)| *candidate == label)
    }

    #[test]
    fn failed_cleanup_never_reaches_data_deletion() {
        for label in [
            "Remove apt packages",
            "Remove layered packages",
            "Stop and disable daemon",
            "Remove desktop settings",
        ] {
            let plan = vec![
                (label, "fail".into()),
                ("Remove config", "delete config".into()),
                ("Remove enrolled face data", "delete faces".into()),
            ];
            let mut executed = Vec::new();
            let result = execute_uninstall_plan(&Term::buffered_stdout(), &plan, |cmd| {
                executed.push(cmd.to_string());
                std::process::Command::new("sh")
                    .args(["-c", "exit 42"])
                    .status()
            });
            assert!(result.is_err(), "{label}");
            assert_eq!(executed, ["fail"], "{label}");
        }
    }

    #[test]
    fn failed_spawn_stops_package_removal() {
        let plan = vec![
            ("Remove apt packages", "remove".into()),
            ("Remove enrolled face data", "delete".into()),
        ];
        let mut attempts = 0;
        let result = execute_uninstall_plan(&Term::buffered_stdout(), &plan, |_| {
            attempts += 1;
            Err(std::io::Error::other("cannot spawn shell"))
        });
        assert!(result.is_err());
        assert_eq!(attempts, 1);
    }

    #[test]
    fn package_removal_commands_propagate_transaction_errors() {
        for manager in [
            PackageManager::Apt,
            PackageManager::Dnf,
            PackageManager::Zypper,
            PackageManager::Pacman,
            PackageManager::RpmOstree,
        ] {
            let mut plan = Vec::new();
            append_package_manager_uninstall_steps(&mut plan, manager);
            let (_, command) = plan
                .iter()
                .find(|(desc, _)| desc.contains("packages"))
                .unwrap();
            // Shell functions isolate the package commands: no system changes or sudo.
            // POSIX shell function names cannot contain the hyphen in dpkg-query.
            let command = command.replace("dpkg-query", "dpkg_query");
            let script = format!(
                "sudo() {{ return 42; }}; rpm() {{ return 0; }}; pacman() {{ return 0; }}; dpkg_query() {{ printf installed; }}; {command}"
            );
            let status = std::process::Command::new("sh")
                .args(["-c", &script])
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(42), "{manager:?}");
        }
    }

    #[test]
    fn uninstall_plan_preserves_face_data_only_when_requested() {
        assert!(plan_has(
            &build_uninstall_plan(false),
            "Remove enrolled face data"
        ));
        assert!(!plan_has(
            &build_uninstall_plan(true),
            "Remove enrolled face data"
        ));
    }

    #[test]
    fn uninstall_always_removes_unmanaged_development_artifacts() {
        let plan = build_uninstall_plan(true);
        assert!(plan_has(&plan, "Remove unmanaged development links/files"));

        let command = remove_unmanaged_install_artifacts_cmd();
        for path in [
            "/usr/bin/parch-hello",
            "/usr/local/bin/parch-hellod",
            "/usr/lib/security/pam_parch_hello.so",
            "/usr/share/gnome-shell/extensions/parch-hello@parchlinux.com/extension.js",
            "/usr/share/polkit-1/actions/com.parchlinux.hello.policy",
            "/usr/local/share/parch-hello-dev",
        ] {
            assert!(command.contains(path), "missing cleanup for {path}");
        }
        assert!(command.contains("[ -L \"$p\" ] || ! owned_by_pkg \"$p\""));
        assert!(command.contains("sudo rm -rf /etc/systemd/system/parch-hellod.service.d"));
    }

    #[test]
    fn uninstall_plan_removes_per_user_extensions_and_core_dumps() {
        let plan = build_uninstall_plan(true);
        assert!(plan_has(&plan, "Remove per-user GNOME extension copies"));
        assert!(plan_has(
            &plan,
            "Disable the Cinnamon extension and remove its settings"
        ));
        assert!(plan_has(&plan, "Remove parch-hello core dumps"));

        let (_, cmd) = plan
            .iter()
            .find(|(desc, _)| *desc == "Remove per-user GNOME extension copies")
            .unwrap();
        assert!(cmd.contains("/home/*/.local/share/gnome-shell/extensions"));
        assert!(cmd.contains("/root/.local/share/gnome-shell/extensions"));

        let (_, cmd) = plan
            .iter()
            .find(|(desc, _)| *desc == "Remove parch-hello core dumps")
            .unwrap();
        assert!(cmd.contains("/var/lib/systemd/coredump"));
    }

    #[test]
    fn pacman_removal_covers_debug_split_packages() {
        let command = remove_pacman_packages_cmd();
        assert!(command.contains("parch-hello-bin"));
        assert!(command.starts_with("for base in parch-hello-omarchy-bin parch-hello-omarchy parch-hello "));
        assert!(command.contains("\"$base-debug\" \"$base\""));

        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(&command)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "invalid pacman removal shell command: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn zypper_removal_covers_all_native_packages() {
        let command = remove_zypper_packages_cmd();
        for package in [
            "parch-hello",
            "parch-hello-gui",
            "parch-hello-gnome-extension",
            "parch-hello-hyprlock",
            "parch-hello-kde",
            "parch-hello-omarchy",
        ] {
            assert!(
                command.contains(package),
                "missing zypper removal for {package}"
            );
        }
        assert!(command.contains("zypper --non-interactive remove --no-confirm"));

        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(&command)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "invalid zypper removal shell command: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn suse_uninstall_removes_both_pam_config_definitions() {
        let command = remove_suse_pam_configuration_cmd();
        assert!(command.contains("pam-config --delete --parch-hello"));
        assert!(command.contains("pam-config --delete --parch-hello_grosshack"));
        assert!(command.contains("pam-config --update"));

        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(&command)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "invalid openSUSE PAM cleanup shell command: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn suse_uninstall_branch_removes_packages_pam_repo_and_imported_key() {
        let mut plan = Vec::new();
        append_package_manager_uninstall_steps(&mut plan, PackageManager::Zypper);

        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].0, "Remove openSUSE PAM configuration");
        assert_eq!(plan[1].0, "Remove zypper packages");
        assert_eq!(plan[2].0, "Remove zypper repo + key");

        let command = &plan[2].1;
        assert!(command.contains("/etc/zypp/repos.d/parch-hello.repo"));
        assert!(command.contains("/etc/pki/rpm-gpg/RPM-GPG-KEY-parch-hello"));
        assert!(command.contains("gpg-pubkey-5c1c7c98-*)"));
        assert!(command.contains("sudo rpm -e \"$key_package\""));
        assert_eq!(
            PARCH_REPO_KEY_FINGERPRINT,
            "505AC1C71AFEDBD5555235F6CB4FA24E5C1C7C98"
        );
        assert!(!command.contains("rpm -e gpg-pubkey*"));

        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(command)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "invalid openSUSE repo/key cleanup shell command: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn open_suse_package_manager_precedes_dnf_when_both_are_available() {
        assert_eq!(
            package_manager_from_availability(false, true, true, false, false),
            Some(PackageManager::Zypper)
        );
        assert_eq!(
            package_manager_from_availability(true, true, true, false, false),
            Some(PackageManager::Zypper)
        );
    }

    #[test]
    fn rpm_ostree_package_manager_precedes_dnf_when_both_are_available() {
        assert_eq!(
            package_manager_from_availability(false, false, true, false, true),
            Some(PackageManager::RpmOstree)
        );
        assert_eq!(
            package_manager_from_availability(false, false, true, false, false),
            Some(PackageManager::Dnf)
        );
    }

    #[test]
    fn rpm_ostree_package_cleanup_is_valid_shell() {
        let command = remove_rpm_ostree_packages_cmd();
        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(&command)
            .output()
            .expect("failed to run sh -n");
        assert!(
            output.status.success(),
            "invalid rpm-ostree cleanup shell command: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn unmanaged_development_artifact_cleanup_is_valid_shell() {
        let command = remove_unmanaged_install_artifacts_cmd();
        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(&command)
            .output()
            .unwrap();

        assert!(
            output.status.success(),
            "invalid cleanup shell command: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn arch_pam_cleanup_handles_package_and_dev_link_markers() {
        let command = remove_arch_pam_configuration_cmd();
        assert!(command.contains("/etc/parch-hello/pam-arch.configured"));
        assert!(command.contains("/etc/parch-hello/pam-arch.dev-configured"));
        assert!(command.contains("sed -i '/pam_parch_hello/d'"));
        assert!(command.contains("/etc/pam.d/sudo"));
        assert!(command.contains("/etc/parch-hello/pam-arch.polkit-configured"));
        assert!(command.contains("/etc/parch-hello/pam-arch.polkit-dev-configured"));
        assert!(command.contains("rm -f"));
    }

    #[test]
    fn every_package_manager_removes_the_cinnamon_extension() {
        for manager in [
            PackageManager::Apt,
            PackageManager::Zypper,
            PackageManager::Dnf,
            PackageManager::RpmOstree,
            PackageManager::Pacman,
        ] {
            let mut plan = Vec::new();
            append_package_manager_uninstall_steps(&mut plan, manager);
            assert!(
                plan.iter()
                    .any(|(_, cmd)| cmd.contains("parch-hello-cinnamon-extension")),
                "{manager:?} leaves parch-hello-cinnamon-extension installed"
            );
        }
        assert!(remove_pacman_packages_cmd().contains("parch-hello-cinnamon-extension-bin"));
    }

    #[test]
    fn which_finds_a_real_binary_and_not_an_invented_one() {
        assert!(which("sh"), "sh must exist wherever the uninstaller runs");
        assert!(!which("parch-hello-definitely-not-a-real-binary"));
    }

    #[test]
    fn the_gnome_cleanup_commands_are_valid_shell() {
        for (label, command) in [
            ("gnome user settings", reset_gnome_user_settings_cmd()),
            ("gdm dconf overrides", remove_gdm_dconf_overrides_cmd()),
            ("gnome system settings", refresh_gnome_system_settings_cmd()),
        ] {
            is_valid_shell(&command).unwrap_or_else(|e| panic!("invalid {label} command: {e}"));
        }
    }

    #[test]
    fn the_distro_cleanup_commands_are_valid_shell() {
        for (label, command) in [
            ("authselect restore", restore_authselect_cmd()),
            ("arch pam", remove_arch_pam_configuration_cmd()),
            ("pacman packages", remove_pacman_packages_cmd()),
            ("zypper packages", remove_zypper_packages_cmd()),
            ("suse pam", remove_suse_pam_configuration_cmd()),
            ("zypper repo and key", remove_zypper_repo_and_key_cmd()),
        ] {
            is_valid_shell(&command).unwrap_or_else(|e| panic!("invalid {label} command: {e}"));
        }
    }

    #[test]
    fn every_uninstall_step_is_valid_shell() {
        for keep_data in [true, false] {
            for (label, command) in build_uninstall_plan(keep_data) {
                is_valid_shell(&command).unwrap_or_else(|e| {
                    panic!("invalid step {label:?} (keep_data={keep_data}): {e}")
                });
            }
        }
    }

    #[test]
    fn the_uninstall_plan_has_no_duplicate_or_unlabelled_steps() {
        let plan = build_uninstall_plan(false);
        assert!(!plan.is_empty());

        let mut labels: Vec<&str> = plan.iter().map(|(label, _)| *label).collect();
        let before = labels.len();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(before, labels.len(), "the plan repeats a step label");

        for (label, command) in &plan {
            assert!(
                !label.is_empty(),
                "every step needs a label to show the user"
            );
            assert!(
                !command.trim().is_empty(),
                "step {label:?} has nothing to run"
            );
        }
    }

    #[test]
    fn files_in_home_directories_are_removed_as_their_owner() {
        let plan = build_uninstall_plan(true);
        let home_steps = [
            "Remove per-user GNOME extension copies",
            "Remove the installer's one-shot GNOME enable",
            "Remove hyprlock Parch Hello PAM references",
        ];
        for label in home_steps {
            let (_, cmd) = plan.iter().find(|(desc, _)| *desc == label).unwrap();
            assert!(cmd.contains("sudo -u \"$owner\""), "{label}: {cmd}");
            assert!(!cmd.contains("sudo rm"), "{label}: {cmd}");
            assert!(!cmd.contains("sudo sed"), "{label}: {cmd}");
            assert!(!cmd.contains("sudo grep"), "{label}: {cmd}");
        }
        let cinnamon = reset_cinnamon_user_settings_cmd();
        assert!(cinnamon.contains(r#"sudo -u "$user" rm -rf"#));
        assert!(!cinnamon.contains("sudo rm"));
    }

    #[test]
    fn the_gnome_extension_uuid_is_spelled_the_same_way_everywhere() {
        for command in [
            reset_gnome_user_settings_cmd(),
            remove_unmanaged_install_artifacts_cmd(),
        ] {
            assert!(
                command.contains("parch-hello@parchlinux.com"),
                "the shell cleanup must target the packaged extension uuid: {command}"
            );
        }
    }

    fn is_valid_shell(command: &str) -> Result<(), String> {
        let output = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(command)
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        }
    }
}
