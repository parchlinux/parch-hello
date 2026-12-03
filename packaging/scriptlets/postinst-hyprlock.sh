#!/bin/sh
# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

cat <<'EOF'

Parch Hello hyprlock PAM service installed at /etc/pam.d/hyprlock-parch-hello
To enable face unlock in hyprlock, add to ~/.config/hypr/hyprlock.conf:

    auth {
        pam {
            module = hyprlock-parch-hello
        }
    }

For simultaneous face + password mode, use:

            module = hyprlock-parch-hello-simultaneous

Docs: https://parch-hello.parchlinux.com/guide/hyprland
EOF
