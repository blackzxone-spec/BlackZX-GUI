import QtQuick
import QtQuick.Controls
import Quickshell
import Quickshell.Widgets
import Quickshell.Wayland

// SW-dock: нижняя плашка с реальными иконками приложений (icon theme), клик — запуск
ShellRoot {
    readonly property var apps: [
        { png: "/home/blzx/.config/waybar/icons/term.png",  name: "Foot",      cmd: ["foot"] },
        { png: "/home/blzx/.config/waybar/icons/web.png",   name: "Brave",     cmd: ["brave"] },
        { png: "/home/blzx/.config/waybar/icons/files.png", name: "Thunar",    cmd: ["thunar"] },
        { png: "/home/blzx/.config/waybar/icons/chat.png",  name: "Telegram",  cmd: ["Telegram"] },
        { png: "/home/blzx/.config/waybar/icons/sys.png", name: "Yandex Music", cmd: ["/home/blzx/.local/bin/yamusic-rs"] }
    ]

    Variants {
        model: Quickshell.screens
        PanelWindow {
            required property var modelData
            screen: modelData
            anchors { bottom: true; left: true; right: true }
            exclusiveZone: 0
            implicitHeight: 52
            color: "transparent"
            WlrLayershell.namespace: "swdock"

            Rectangle {
                anchors.centerIn: parent
                width: row.implicitWidth + 28
                height: 42
                radius: 14
                color: "#e605070a"
                border.color: "#57500f"

                Row {
                    id: row
                    anchors.centerIn: parent
                    spacing: 8
                    Repeater {
                        model: apps
                        delegate: Item {
                            width: 34
                            height: 34
                            Image {
                                anchors.fill: parent
                                source: modelData.png
                                fillMode: Image.PreserveAspectFit
                            }
                            MouseArea {
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: Quickshell.execDetached(modelData.cmd)
                            }
                            ToolTip {
                                text: modelData.name
                                delay: 300
                            }
                        }
                    }
                }
            }
        }
    }
}