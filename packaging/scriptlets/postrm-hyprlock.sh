#!/bin/sh
# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

cat <<'EOF'

Parch Hello hyprlock PAM service removed.
If your hyprlock.conf still references module = hyprlock-parch-hello, hyprlock
will fall back to its default PAM service. Update hyprlock.conf to remove
the reference.
EOF
