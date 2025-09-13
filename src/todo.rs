use std::pin::Pin;
use cxx_qt_lib::{QString, QVariant};
use cxx_qt::*;

#[cxx_qt::bridge]
mod qobject {

    unsafe extern "C++" {
        include!(<QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;

        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
    }

    #[qenum(TodoList)]
    enum TodoRole {
        Done,
        Text,
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        type TodoList = super::TodoListRust;

        #[cxx_override]
        #[rust_name = "row_count"]
        fn rowCount(self: &TodoList, parent: &QModelIndex) -> i32;

        #[cxx_override]
        fn data(self: &TodoList, index: &QModelIndex, role: i32) -> QVariant;

        #[cxx_override]
        #[rust_name = "role_names"]
        fn roleNames(self: &TodoList) -> QHash_i32_QByteArray;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[rust_name = "set_checked"]
        fn setChecked(self: Pin<&mut TodoList>, row: i32, checked: bool);

        #[inherit]
        #[rust_name = "begin_reset_model"]
        fn beginResetModel(self: Pin<&mut TodoList>);

        #[inherit]
        #[rust_name = "end_reset_model"]
        fn endResetModel(self: Pin<&mut TodoList>);

        #[qinvokable]
        #[rust_name = "add_todo"]
        fn addTodo(self: Pin<&mut TodoList>, todo: &QString);
    }

}


pub struct TodoListRust {
    todos: Vec<(bool, QString)>
}

impl Default for TodoListRust {
    fn default() -> Self {
        Self {
            todos: vec![
                (true, QString::from("Hello")),
                (false, QString::from("World")),
            ]
        }
    }
}

use qobject::*;
impl qobject::TodoList {
    fn row_count(&self, _parent: &qobject::QModelIndex) -> i32 {
        self.rust().todos.len() as i32
    }

    fn data(self: &qobject::TodoList, index: &qobject::QModelIndex, role: i32) -> qobject::QVariant {
        let role = TodoRole{ repr: role };

        if let Some ((done, todo)) = self.rust().todos.get(index.row() as usize) {
            match role {
                TodoRole::Text => { return todo.into(); }
                TodoRole::Done => { return done.into(); }
                _ => {}
            }
        }
        QVariant::default()
    }
    
    fn role_names(self: &TodoList) -> QHash_i32_QByteArray {
        let mut hash = QHash_i32_QByteArray::default();
        hash.insert(TodoRole::Done.repr, "done".into());
        hash.insert(TodoRole::Text.repr, "text".into());
        hash   
    }

    fn set_checked(mut self: Pin<&mut TodoList>, row: i32, checked: bool) {
        if let Some ((done, _todo)) = self.as_mut().rust_mut().todos.get_mut(row as usize) {
            if *done != checked {
                *done = checked;
                self.sort();
            }
        }
    }

    fn sort(mut self: Pin<&mut TodoList>) {
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().todos.sort_by_key(|(done, _todo)| *done);
        self.as_mut().end_reset_model();
    }

    fn add_todo(mut self: Pin<&mut TodoList>, todo: &crate::todo::qobject::QString) {
        self.as_mut().rust_mut().todos.push((false, todo.clone()));
        self.sort();
    }
}