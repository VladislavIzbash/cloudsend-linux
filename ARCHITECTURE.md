# Project architecture

Project is divided into three crates:
1. shared - contains non ui related logic that can be reused across apps
2. gtk - gtk desktop app
3. qt - qt desktop app

## GTK app

Built with gtk4 rs. Simple screens are built using code, complex layouts written in xml using templates.
Communicates with tokio runtime in shared via async channel.

## Qt app

UI is build using qml Kirigami framework to achieve KDE native look and feel. For interop between qml and shared crate, cxx qt is used.