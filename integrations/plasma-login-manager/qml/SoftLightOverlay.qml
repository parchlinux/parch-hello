// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

import QtQuick 2.15
import QtQuick.Controls 2.15

Item {
    id: root
    anchors.fill: parent

    property bool softLightActive: false
    property int borderWidth: 48

    Rectangle {
        id: softLightRing
        anchors.fill: parent
        color: "transparent"
        border.color: "#ffffff"
        border.width: root.softLightActive ? root.borderWidth : 0
        opacity: root.softLightActive ? 0.95 : 0.0
        visible: opacity > 0.01

        Behavior on opacity {
            NumberAnimation { duration: 220; easing.type: Easing.InOutQuad }
        }
        Behavior on border.width {
            NumberAnimation { duration: 220; easing.type: Easing.InOutQuad }
        }
    }

    Button {
        id: softLightToggle
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        anchors.margins: 24
        text: root.softLightActive ? "Disable Soft Light" : "Soft Light"
        onClicked: root.softLightActive = !root.softLightActive
    }
}
