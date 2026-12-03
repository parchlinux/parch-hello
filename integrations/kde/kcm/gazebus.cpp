// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

#include "parch-hellobus.h"

#include <KLocalizedString>
#include <QDBusConnection>
#include <QDBusPendingCallWatcher>

namespace Parch HelloBus
{
void call(QObject *owner, const QString &service, const QString &path, const QString &interface, const QString &method, const QVariantList &args, Reply done, int timeoutMs)
{
    auto message = QDBusMessage::createMethodCall(service, path, interface, method);
    message.setArguments(args);
    message.setInteractiveAuthorizationAllowed(true);
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::systemBus().asyncCall(message, timeoutMs), owner);
    QObject::connect(watcher, &QDBusPendingCallWatcher::finished, owner, [done = std::move(done)](QDBusPendingCallWatcher *self) {
        self->deleteLater();
        if (done) {
            done(self->reply());
        }
    });
}

QString errorText(const QDBusMessage &reply)
{
    const QString name = reply.errorName();
    if (name == QLatin1String("org.freedesktop.DBus.Error.ServiceUnknown") || name == QLatin1String("org.freedesktop.DBus.Error.NameHasNoOwner")) {
        return i18n("The Parch Hello daemon is not running yet. Its first start downloads face models, which can take a few minutes. This page updates when it is ready.");
    }
    return reply.errorMessage();
}

void callParch Hello(QObject *owner, const QString &method, const QVariantList &args, Reply done)
{
    call(owner, Service, Path, Service, method, args, std::move(done));
}

void sendParch Hello(const QString &method)
{
    QDBusConnection::systemBus().send(QDBusMessage::createMethodCall(Service, Path, Service, method));
}
}
