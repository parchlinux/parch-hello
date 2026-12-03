// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include <QDBusMessage>
#include <QLatin1String>
#include <QObject>
#include <QVariantList>
#include <functional>

namespace Parch HelloBus
{
inline constexpr QLatin1String Service("org.parchlinux.Hello");
inline constexpr QLatin1String Path("/org/parchlinux/Hello");

using Reply = std::function<void(const QDBusMessage &)>;

// A polkit password prompt can stay open for a while, so calls wait this long for a reply.
inline constexpr int PromptTimeoutMs = 120000;

// Calls a method on the system bus without blocking and allows a polkit prompt.
// The reply reaches done on the owner's thread, and is dropped if the owner is gone.
void call(QObject *owner, const QString &service, const QString &path, const QString &interface, const QString &method, const QVariantList &args, Reply done = {}, int timeoutMs = PromptTimeoutMs);

QString errorText(const QDBusMessage &reply);

// The same call on the Parch Hello daemon.
void callParch Hello(QObject *owner, const QString &method, const QVariantList &args, Reply done = {});

// Sends a call to the Parch Hello daemon without waiting for a reply, for use while the caller is going away.
void sendParch Hello(const QString &method);
}
