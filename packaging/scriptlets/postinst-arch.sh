#!/bin/sh
# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

PAM_STATE=/etc/parch-hello/pam-arch.configured
PAM_POLKIT_STATE=/etc/parch-hello/pam-arch.polkit-configured
PAM_SUDO_OPTOUT=/etc/parch-hello/pam-sudo.optout
PAM_OPTOUT=/etc/parch-hello/pam.optout

cpu_lacks_avx2() {
	case "$(uname -m)" in
		x86_64) ;;
		*) return 1 ;;
	esac
	! grep -qw avx2 /proc/cpuinfo 2>/dev/null
}

warn_missing_avx2() {
	cpu_lacks_avx2 || return 0
	printf '\n\033[1;33m[Parch Hello Notice]\033[0m This CPU does not support AVX2.\n' >&2
	printf 'The parch-hellod daemon cannot run here: it would crash with an illegal instruction\n' >&2
	printf 'on every start. The CLI and PAM modules are installed, but face authentication\n' >&2
	printf 'will not work. parch-hellod has been left stopped.\n' >&2
	printf 'See https://parch-hello.parchlinux.com/guide/troubleshooting\n\n' >&2
}

record_edited_pam_file() {
	mkdir -p /etc/parch-hello
	grep -qxF "$1" "$PAM_STATE" 2>/dev/null && return 0
	printf '%s\n' "$1" >> "$PAM_STATE"
}

parch-hello_configured_pam_file() {
	grep -qxF "$1" "$PAM_STATE" 2>/dev/null && return 0
	grep -qxF "$1" "$PAM_POLKIT_STATE" 2>/dev/null && return 0
	return 1
}

pam_auth_stack_supports_parch-hello_insert() {
	awk '
		/^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
		/^[[:space:]]*-?auth[[:space:]]/ {
			found = 1
			if ($0 ~ /pam_faillock\.so/ && $0 ~ /preauth/) next
			if ($0 ~ /^[[:space:]]*-?auth[[:space:]]+(include|substack)[[:space:]]+system-auth([[:space:]]|$)/) exit 0
			if ($0 ~ /^[[:space:]]*-?auth[[:space:]]+(required|requisite)[[:space:]]+pam_unix\.so([[:space:]]|$)/) exit 0
			exit 1
		}
		END { if (!found) exit 2 }
	' "$1"
}

insert_pam_parch-hello() {
	pam_file=$1
	grep -q "pam_parch-hello" "$pam_file" 2>/dev/null && return 0

	supports_insert=0
	pam_auth_stack_supports_parch-hello_insert "$pam_file" || supports_insert=$?
	if [ "$supports_insert" -eq 2 ]; then
		printf '\n\033[1;33m[Parch Hello Notice]\033[0m %s has no supported auth line, so pam_parch-hello.so was not added.\n' "$pam_file" >&2
		printf 'Add a "-auth requisite pam_faillock.so preauth" gate and "auth sufficient pam_parch-hello.so" to it by hand, then restart polkit.\n' >&2
		printf 'See https://parch-hello.parchlinux.com/guide/pam for the full stack.\n\n' >&2
		return 0
	elif [ "$supports_insert" -ne 0 ]; then
		printf '\n\033[1;33m[Parch Hello Notice]\033[0m %s has a custom auth rule before its password stack, so pam_parch-hello.so was not added automatically.\n' "$pam_file" >&2
		printf 'Leaving it unchanged avoids making a successful face match skip an existing MFA or policy gate.\n' >&2
		printf 'Add Parch Hello to this PAM stack by hand after reviewing https://parch-hello.parchlinux.com/guide/pam.\n\n' >&2
		return 0
	fi

	# A sufficient success skips the rest of the stack, so only insert Parch Hello before
	# a recognized password stack and after any leading faillock preauth gates.
	# Requisite fails a locked-out account before face authentication; -auth
	# tolerates a missing faillock module.
	tmp=$(mktemp)
	awk '
		/^[[:space:]]*-?auth[[:space:]]/ && !done {
			if ($0 ~ /pam_faillock\.so/ && $0 ~ /preauth/) {
				seen_preauth = 1
				print
				next
			}
			if (!seen_preauth) print "-auth       requisite     pam_faillock.so preauth"
			print "auth        sufficient    pam_parch-hello.so"
			done = 1
		}
		{ print }
	' "$pam_file" > "$tmp" && install -m 644 "$tmp" "$pam_file"
	rm -f "$tmp"

	if grep -q "pam_parch-hello" "$pam_file" 2>/dev/null; then
		record_edited_pam_file "$pam_file"
		return 0
	fi

	printf '\n\033[1;33m[Parch Hello Notice]\033[0m Could not add pam_parch-hello.so to %s.\n' "$pam_file" >&2
	printf 'See https://parch-hello.parchlinux.com/guide/pam for the full stack.\n\n' >&2
}

record_pam_sudo_optout() {
	mkdir -p /etc/parch-hello
	[ -e "$PAM_SUDO_OPTOUT" ] && return 0
	cat > "$PAM_SUDO_OPTOUT" <<-EOF
	# Parch Hello leaves /etc/pam.d/sudo alone while this file exists.
	# Delete it to let the next install or upgrade add pam_parch-hello.so back.
	EOF
	chmod 644 "$PAM_SUDO_OPTOUT"

	printf '\n\033[1;33m[Parch Hello Notice]\033[0m pam_parch-hello.so is no longer in /etc/pam.d/sudo, so face\n' >&2
	printf 'authentication for sudo stays off. Recorded in %s;\n' "$PAM_SUDO_OPTOUT" >&2
	printf 'delete that file to let Parch Hello configure sudo again.\n\n' >&2
}

notice_pam_sudo_configured() {
	printf '\n\033[1;33m[Parch Hello Notice]\033[0m Added a faillock preauth gate and "auth sufficient pam_parch-hello.so" to /etc/pam.d/sudo.\n' >&2
	printf 'That file belongs to the sudo package, so pacman now treats it as modified and\n' >&2
	printf 'will write /etc/pam.d/sudo.pacnew on later sudo updates; merge those by hand.\n' >&2
	printf 'To opt out, delete the pam_parch-hello.so line. Parch Hello will not put it back.\n' >&2
	printf 'See https://parch-hello.parchlinux.com/guide/pam\n\n' >&2
}

configure_pam_sudo() {
	pam_file=/etc/pam.d/sudo
	[ -f "$pam_file" ] || return 0
	[ -e "$PAM_SUDO_OPTOUT" ] && return 0
	grep -q "pam_parch-hello" "$pam_file" 2>/dev/null && return 0

	if parch-hello_configured_pam_file "$pam_file"; then
		record_pam_sudo_optout
		return 0
	fi

	insert_pam_parch-hello "$pam_file"
	grep -q "pam_parch-hello" "$pam_file" 2>/dev/null || return 0
	notice_pam_sudo_configured
}

configure_pam_polkit() {
	pam_file=/etc/pam.d/polkit-1
	if [ -f "$pam_file" ]; then
		grep -q "pam_parch-hello" "$pam_file" 2>/dev/null && return 0
		parch-hello_configured_pam_file "$pam_file" && return 0
		mkdir -p /etc/parch-hello
		[ -f /etc/parch-hello/polkit-1.pam.bak ] || cp -p "$pam_file" /etc/parch-hello/polkit-1.pam.bak
		insert_pam_parch-hello "$pam_file"
		return 0
	fi

	parch-hello_configured_pam_file "$pam_file" && return 0

	cat > "$pam_file" <<-EOF
	#%PAM-1.0
	-auth       requisite     pam_faillock.so preauth
	auth       sufficient   pam_parch-hello.so
	auth       include      system-auth
	account    include      system-auth
	password   include      system-auth
	session    include      system-auth
	EOF
	chmod 644 "$pam_file"

	mkdir -p /etc/parch-hello
	printf '%s\n' "$pam_file" > "$PAM_POLKIT_STATE"
}

check_deprecated_pam_grosshack() {
	if [ -d /etc/pam.d ] && grep -rnE '^[[:space:]]*[^#].*pam_parch-hello_grosshack\.so' /etc/pam.d/ >/dev/null 2>&1; then
		printf '\n\033[1;33m[Parch Hello Notice]\033[0m Found legacy pam_parch-hello_grosshack.so in /etc/pam.d/:\n' >&2
		grep -rnE '^[[:space:]]*[^#].*pam_parch-hello_grosshack\.so' /etc/pam.d/ 2>/dev/null | head -n 5 | sed 's/^/  /' >&2
		printf 'This module is deprecated and will be removed in a future release.\n' >&2
		printf 'Please update your PAM configuration to use: pam_parch-hello.so simultaneous\n' >&2
		printf 'Run "parch-hello doctor" for more information.\n\n' >&2
	fi
}

check_deprecated_pam_grosshack
warn_missing_avx2
if [ ! -e "$PAM_OPTOUT" ]; then
	configure_pam_sudo
	configure_pam_polkit
fi

if [ -d /run/systemd/system ]; then
	systemctl daemon-reload >/dev/null 2>&1 || true
	dbus-send --system --type=method_call --dest=org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus.ReloadConfig >/dev/null 2>&1 || true
	if ! cpu_lacks_avx2; then
		systemctl --no-block try-restart parch-hellod >/dev/null 2>&1 || true
	fi
fi
