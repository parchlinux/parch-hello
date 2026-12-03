#!/bin/sh
# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

flag=/etc/parch-hello/pam-arch.configured
if [ -f "$flag" ]; then
    while IFS= read -r f; do
        [ -f "$f" ] || continue
        sed -i '/pam_parch-hello/d; /^-auth       requisite     pam_faillock\.so preauth$/d' "$f" || true
    done < "$flag"
    rm -f "$flag" || true
fi

sed -i '/pam_parch-hello/d; /^-auth       requisite     pam_faillock\.so preauth$/d' /etc/pam.d/sudo 2>/dev/null || true

flag=/etc/parch-hello/pam-arch.polkit-configured
if [ -f "$flag" ]; then
    while IFS= read -r f; do
        rm -f "$f" || true
    done < "$flag"
    rm -f "$flag" || true
fi

rm -f /etc/parch-hello/polkit-1.pam.bak || true
rm -f /etc/parch-hello/pam-sudo.optout || true
