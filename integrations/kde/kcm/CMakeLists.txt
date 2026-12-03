# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later

cmake_minimum_required(VERSION 3.20)
project(kcm_parch-hello LANGUAGES CXX)

find_package(ECM 6.0 REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})

include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings NO_POLICY_SCOPE)

find_package(Qt6 REQUIRED COMPONENTS Core DBus Quick)
find_package(KF6 REQUIRED COMPONENTS CoreAddons I18n KCMUtils Kirigami)

add_definitions(-DTRANSLATION_DOMAIN="kcm_parch-hello")

kcmutils_add_qml_kcm(kcm_parch-hello SOURCES parch-hellobus.cpp parch-hellokcm.cpp facemodel.cpp parch-hellosettings.cpp)
target_link_libraries(kcm_parch-hello PRIVATE Qt6::Core Qt6::DBus Qt6::Quick KF6::CoreAddons KF6::I18n KF6::KCMUtilsQuick)
install(FILES com.parchlinux.hello.Settings.desktop DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES ../../../packaging/gui/com.parchlinux.hello.svg DESTINATION ${KDE_INSTALL_ICONDIR}/hicolor/scalable/apps RENAME com.parchlinux.hello.Settings.svg)
ki18n_install(po)
