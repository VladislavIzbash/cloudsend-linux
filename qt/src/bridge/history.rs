use core::pin::Pin;

use cloudsend_shared::format_size;
use cloudsend_shared::history::{History, TransferRecord, TransferStatus};
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QByteArray, QString, QVariant};

// Custom data roles exposed to the QML delegate, starting at Qt::UserRole. Each
// stands in for one read-only field of a finished transfer.
const FILENAME_ROLE: i32 = 256;
const PATH_ROLE: i32 = 257;
const STATUS_ROLE: i32 = 258;
const SIZE_ROLE: i32 = 259;
const COMPLETED_AT_ROLE: i32 = 260;
const ICON_NAME_ROLE: i32 = 261;

#[cxx_qt::bridge]
pub mod ffi {
    extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        // QAbstractListModel of completed transfers, read from the history db.
        // Each row is a read-only record; its fields are exposed as model roles.
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        type HistoryModel = super::HistoryModelRust;

        // Reloads the records from the history database.
        #[qinvokable]
        fn refresh(self: Pin<&mut HistoryModel>);

        #[qinvokable]
        #[cxx_override]
        fn row_count(self: &HistoryModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        fn data(self: &HistoryModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        fn role_names(self: &HistoryModel) -> QHash_i32_QByteArray;
    }

    // Base-class helpers cxx-qt lets us call to drive the model reset signals.
    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[inherit]
        fn begin_reset_model(self: Pin<&mut HistoryModel>);

        #[inherit]
        fn end_reset_model(self: Pin<&mut HistoryModel>);
    }
}

#[derive(Default)]
pub struct HistoryModelRust {
    records: Vec<TransferRecord>,
}

impl ffi::HistoryModel {
    fn refresh(mut self: Pin<&mut Self>) {
        self.as_mut().begin_reset_model();
        let records = History::list().unwrap_or_else(|err| {
            eprintln!("failed to load transfer history: {err}");
            Vec::new()
        });
        self.as_mut().rust_mut().records = records;
        self.as_mut().end_reset_model();
    }

    fn row_count(&self, _parent: &ffi::QModelIndex) -> i32 {
        self.records.len() as i32
    }

    fn data(&self, index: &ffi::QModelIndex, role: i32) -> QVariant {
        let row = index.row();
        if row < 0 || row as usize >= self.records.len() {
            return QVariant::default();
        }

        let record = &self.records[row as usize];
        match role {
            FILENAME_ROLE => QVariant::from(&QString::from(record.filename.as_str())),
            PATH_ROLE => QVariant::from(&QString::from(record.path.to_string_lossy().as_ref())),
            STATUS_ROLE => {
                let status = match record.status {
                    TransferStatus::Success => "success",
                    TransferStatus::Error => "error",
                };
                QVariant::from(&QString::from(status))
            }
            SIZE_ROLE => QVariant::from(&QString::from(format_size(record.size).as_str())),
            // QML reads this as a Number of seconds since the Unix epoch.
            COMPLETED_AT_ROLE => QVariant::from(&(record.completed_at as f64)),
            ICON_NAME_ROLE => {
                let path = QString::from(record.path.to_string_lossy().as_ref());
                QVariant::from(&crate::bridge::ffi::icon_name_for_file(&path))
            }
            _ => QVariant::default(),
        }
    }

    fn role_names(&self) -> ffi::QHash_i32_QByteArray {
        let mut roles = ffi::QHash_i32_QByteArray::default();
        roles.insert(FILENAME_ROLE, QByteArray::from("filename"));
        roles.insert(PATH_ROLE, QByteArray::from("path"));
        roles.insert(STATUS_ROLE, QByteArray::from("status"));
        roles.insert(SIZE_ROLE, QByteArray::from("size"));
        roles.insert(COMPLETED_AT_ROLE, QByteArray::from("completedAt"));
        roles.insert(ICON_NAME_ROLE, QByteArray::from("iconName"));
        roles
    }
}
