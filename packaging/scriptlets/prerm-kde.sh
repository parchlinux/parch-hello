#!/bin/sh
# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later
set -e

case "${1:-}" in
1 | 2 | upgrade | failed-upgrade | abort-upgrade | abort-install) exit 0 ;;
esac

[ -x /usr/bin/parch-hello-kde-pam ] || exit 0
/usr/bin/parch-hello-kde-pam disable || true
/usr/bin/parch-hello-kde-pam disable-login || true
