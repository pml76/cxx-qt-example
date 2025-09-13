use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    CxxQtBuilder::new()
        .qml_module(QmlModule {
            uri: "com.todo",
            qml_files: &["qml/main.qml"],
            rust_files: &["src/todo.rs"],
            ..Default::default()
        })
        .qt_module("network")
        .build();
}