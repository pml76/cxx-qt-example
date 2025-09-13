import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

import com.todo

ApplicationWindow {
    width: 640
    height: 480
    visible: true

    title: qsTr("ToDo List")

    TodoList {
        id: todoList
    }

    Component {
        id: todoDelegate

        CheckBox {
            width: ListView.view.width
            checked: model.done
            text: model.text

            font.strikeout: model.done

            onCheckedChanged: {
                if(checked !== model.done) {
                    todoList.setChecked(model.index, checked);
                }
            }
        }
    }

    ListView {
        anchors.fill: parent
        model: todoList
        delegate: todoDelegate

        spacing: 10
    }

    footer: RowLayout {
        TextField {
            id: newTodo
            Layout.fillWidth: true
            placeholderText: qsTr("Add new ToDo")
        }
        Button {
            text: qsTr("Add")
            onClicked: {
                todoList.addTodo(newTodo.text);
            }
        }
    }



    
}
