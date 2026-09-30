"""
XFA PDF Viewer - Modern, high-performance desktop viewer for XFA and standard PDF files.
"""

import sys
import os
import time
from pathlib import Path

from PySide6.QtWidgets import (
    QApplication, QMainWindow, QWidget, QVBoxLayout, QHBoxLayout,
    QToolBar, QLabel, QSpinBox, QPushButton, QFileDialog,
    QScrollArea, QSplitter, QListWidget, QListWidgetItem,
    QStatusBar, QMessageBox, QFrame, QSizePolicy
)
from PySide6.QtCore import Qt, QSize, QPoint, Signal, QThread
from PySide6.QtGui import (
    QIcon, QPixmap, QImage, QPainter, QColor, QFont,
    QAction, QKeySequence, QWheelEvent, QMouseEvent, QCursor
)
from PySide6.QtPrintSupport import QPrinter, QPrintDialog

# Import the XFA engine
script_dir = Path(__file__).resolve().parent
sys.path.insert(0, str(script_dir))
from xfa_engine import XfaDocument


class PageCanvas(QWidget):
    """Widget displaying the rendered PDF page with zoom and pan."""
    def __init__(self, parent=None):
        super().__init__(parent)
        self._pixmap = None
        self._rotation = 0
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setBackgroundRole(QFrame.ColorRole.NoRole)

    def set_page_image(self, pil_image, rotation=0):
        if pil_image is None:
            self._pixmap = None
        else:
            data = pil_image.tobytes("raw", "RGBA")
            qimg = QImage(data, pil_image.width, pil_image.height, QImage.Format.Format_RGBA8888)
            self._pixmap = QPixmap.fromImage(qimg)
            self._rotation = rotation
        self.updateGeometry()
        self.update()

    def sizeHint(self):
        if self._pixmap:
            # account for margin
            return QSize(self._pixmap.width() + 40, self._pixmap.height() + 40)
        return QSize(600, 800)

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)

        # Draw dark/neutral background
        bg_color = QColor(45, 45, 48)
        painter.fillRect(self.rect(), bg_color)

        if not self._pixmap:
            painter.setPen(QColor(180, 180, 180))
            painter.setFont(QFont("Segoe UI", 12))
            painter.drawText(self.rect(), Qt.AlignmentFlag.AlignCenter, "No PDF Loaded")
            return

        pw = self._pixmap.width()
        ph = self._pixmap.height()

        # Center in canvas
        x = max(20, (self.width() - pw) // 2)
        y = max(20, (self.height() - ph) // 2)

        # Draw subtle drop shadow
        shadow_rect = (x + 4, y + 4, pw, ph)
        painter.fillRect(*shadow_rect, QColor(0, 0, 0, 90))

        # Draw page border
        border_rect = (x - 1, y - 1, pw + 2, ph + 2)
        painter.fillRect(*border_rect, QColor(30, 30, 30))

        # Draw page pixmap
        painter.drawPixmap(x, y, self._pixmap)


class XfaViewerWindow(QMainWindow):
    def __init__(self, initial_pdf=None):
        super().__init__()
        self.setWindowTitle("XFA PDF Viewer")
        self.resize(1100, 850)

        self.current_doc = None
        self.current_file_path = None
        self.current_page_index = 0
        self.zoom_factor = 1.0
        self.current_rotation = 0

        self._setup_ui()
        self._setup_shortcuts()

        if initial_pdf and os.path.exists(initial_pdf):
            self.load_pdf(initial_pdf)

    def _setup_ui(self):
        # Central splitter: Left sidebar (thumbnails) | Right view (canvas in scroll area)
        self.splitter = QSplitter(Qt.Orientation.Horizontal, self)
        self.setCentralWidget(self.splitter)

        # Sidebar for thumbnails
        self.sidebar_widget = QWidget()
        sidebar_layout = QVBoxLayout(self.sidebar_widget)
        sidebar_layout.setContentsMargins(4, 4, 4, 4)

        sidebar_header = QLabel("Pages")
        sidebar_header.setFont(QFont("Segoe UI", 10, QFont.Weight.Bold))
        sidebar_header.setStyleSheet("color: #DDD; padding: 4px;")
        sidebar_layout.addWidget(sidebar_header)

        self.thumb_list = QListWidget()
        self.thumb_list.setIconSize(QSize(100, 140))
        self.thumb_list.setStyleSheet(
            "QListWidget { background-color: #252526; color: #FFF; border: none; } "
            "QListWidget::item { padding: 4px; border-radius: 4px; } "
            "QListWidget::item:selected { background-color: #094771; }"
        )
        self.thumb_list.currentRowChanged.connect(self._on_thumbnail_clicked)
        sidebar_layout.addWidget(self.thumb_list)

        self.splitter.addWidget(self.sidebar_widget)
        self.splitter.setSizes([160, 940])

        # Main scroll area
        self.scroll_area = QScrollArea()
        self.scroll_area.setWidgetResizable(True)
        self.scroll_area.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.scroll_area.setStyleSheet("QScrollArea { background-color: #2D2D30; border: none; }")

        self.canvas = PageCanvas()
        self.scroll_area.setWidget(self.canvas)
        self.splitter.addWidget(self.scroll_area)

        # Toolbar
        self._create_toolbar()

        # Status Bar
        self.status_bar = QStatusBar()
        self.status_bar.setStyleSheet("background-color: #1E1E1E; color: #CCCCCC; font-size: 11px;")
        self.setStatusBar(self.status_bar)

        self.status_type_label = QLabel("Ready")
        self.status_type_label.setStyleSheet("padding: 2px 6px; font-weight: bold; border-radius: 3px;")
        self.status_info_label = QLabel("")
        self.status_bar.addWidget(self.status_type_label)
        self.status_bar.addPermanentWidget(self.status_info_label)

    def _create_toolbar(self):
        tb = QToolBar("Main Toolbar")
        tb.setMovable(False)
        tb.setStyleSheet("""
            QToolBar { background-color: #333337; border-bottom: 1px solid #3F3F46; spacing: 6px; padding: 4px; }
            QToolButton { color: #FFFFFF; background-color: #3E3E42; border: 1px solid #555555; border-radius: 4px; padding: 4px 8px; }
            QToolButton:hover { background-color: #505054; border-color: #007ACC; }
            QToolButton:pressed { background-color: #007ACC; }
            QLabel { color: #DDDDDD; font-size: 12px; }
            QSpinBox { background-color: #252526; color: #FFFFFF; border: 1px solid #555555; border-radius: 3px; padding: 2px 4px; }
        """)
        self.addToolBar(tb)

        # Open File
        act_open = tb.addAction("Open...")
        act_open.setShortcut(QKeySequence.StandardKey.Open)
        act_open.triggered.connect(self._on_open_file)

        tb.addSeparator()

        # Navigation
        self.btn_first = QPushButton("|<")
        self.btn_first.setFixedWidth(30)
        self.btn_first.clicked.connect(self._goto_first)
        tb.addWidget(self.btn_first)

        self.btn_prev = QPushButton("<")
        self.btn_prev.setFixedWidth(30)
        self.btn_prev.clicked.connect(self._goto_prev)
        tb.addWidget(self.btn_prev)

        tb.addWidget(QLabel(" Page: "))
        self.spin_page = QSpinBox()
        self.spin_page.setMinimum(1)
        self.spin_page.setMaximum(1)
        self.spin_page.valueChanged.connect(self._on_spin_page_changed)
        tb.addWidget(self.spin_page)

        self.lbl_total_pages = QLabel(" / 1 ")
        tb.addWidget(self.lbl_total_pages)

        self.btn_next = QPushButton(">")
        self.btn_next.setFixedWidth(30)
        self.btn_next.clicked.connect(self._goto_next)
        tb.addWidget(self.btn_next)

        self.btn_last = QPushButton(">|")
        self.btn_last.setFixedWidth(30)
        self.btn_last.clicked.connect(self._goto_last)
        tb.addWidget(self.btn_last)

        tb.addSeparator()

        # Zoom Controls
        btn_zoom_out = QPushButton("-")
        btn_zoom_out.setFixedWidth(28)
        btn_zoom_out.clicked.connect(self._zoom_out)
        tb.addWidget(btn_zoom_out)

        self.lbl_zoom = QLabel(" 100% ")
        tb.addWidget(self.lbl_zoom)

        btn_zoom_in = QPushButton("+")
        btn_zoom_in.setFixedWidth(28)
        btn_zoom_in.clicked.connect(self._zoom_in)
        tb.addWidget(btn_zoom_in)

        btn_fit_width = QPushButton("Fit Width")
        btn_fit_width.clicked.connect(self._fit_width)
        tb.addWidget(btn_fit_width)

        btn_fit_page = QPushButton("Fit Page")
        btn_fit_page.clicked.connect(self._fit_page)
        tb.addWidget(btn_fit_page)

        btn_100 = QPushButton("100%")
        btn_100.clicked.connect(self._zoom_100)
        tb.addWidget(btn_100)

        tb.addSeparator()

        # Export / Print
        btn_save_img = QPushButton("Export PNG")
        btn_save_img.clicked.connect(self._export_png)
        tb.addWidget(btn_save_img)

        btn_print = QPushButton("Print")
        btn_print.clicked.connect(self._print_doc)
        tb.addWidget(btn_print)

        tb.addSeparator()

        # Toggle Sidebar
        self.btn_sidebar = QPushButton("Pages Panel")
        self.btn_sidebar.setCheckable(True)
        self.btn_sidebar.setChecked(True)
        self.btn_sidebar.clicked.connect(self._toggle_sidebar)
        tb.addWidget(self.btn_sidebar)

    def _setup_shortcuts(self):
        # Keyboard shortcuts
        QAction("Next Page", self, shortcut=QKeySequence(Qt.Key.Key_PageDown), triggered=self._goto_next)
        QAction("Prev Page", self, shortcut=QKeySequence(Qt.Key.Key_PageUp), triggered=self._goto_prev)

    def _toggle_sidebar(self):
        self.sidebar_widget.setVisible(self.btn_sidebar.isChecked())

    def _on_open_file(self):
        path, _ = QFileDialog.getOpenFileName(
            self, "Open PDF Document", "", "PDF Files (*.pdf);;All Files (*.*)"
        )
        if path:
            self.load_pdf(path)

    def load_pdf(self, file_path):
        try:
            if self.current_doc:
                self.current_doc.close()
                self.current_doc = None

            self.current_doc = XfaDocument(file_path)
            self.current_file_path = file_path
            self.current_page_index = 0
            self.zoom_factor = 1.0

            total_pages = self.current_doc.page_count
            self.spin_page.blockSignals(True)
            self.spin_page.setMaximum(total_pages)
            self.spin_page.setValue(1)
            self.spin_page.blockSignals(False)
            self.lbl_total_pages.setText(f" / {total_pages} ")

            fname = os.path.basename(file_path)
            self.setWindowTitle(f"{fname} - XFA PDF Viewer")

            # Update XFA badge in status bar
            if self.current_doc.is_xfa:
                self.status_type_label.setText(" Dynamic XFA Form ")
                self.status_type_label.setStyleSheet("background-color: #007ACC; color: white; border-radius: 3px; font-weight: bold;")
            else:
                self.status_type_label.setText(" Standard PDF ")
                self.status_type_label.setStyleSheet("background-color: #4CAF50; color: white; border-radius: 3px; font-weight: bold;")

            self._populate_thumbnails()
            self._render_current_page()
            self._fit_width()

        except Exception as e:
            QMessageBox.critical(self, "Error Opening PDF", f"Failed to open PDF:\n{e}")

    def _populate_thumbnails(self):
        self.thumb_list.blockSignals(True)
        self.thumb_list.clear()
        if not self.current_doc:
            self.thumb_list.blockSignals(False)
            return

        total = self.current_doc.page_count
        # Limit thumbnail generation to first 50 pages for fast initial load
        limit = min(total, 50)
        for i in range(limit):
            try:
                img = self.current_doc.render_page(i, max_dimension=120)
                data = img.tobytes("raw", "RGBA")
                qimg = QImage(data, img.width, img.height, QImage.Format.Format_RGBA8888)
                item = QListWidgetItem(QIcon(QPixmap.fromImage(qimg)), f"Page {i + 1}")
                self.thumb_list.addItem(item)
            except Exception:
                item = QListWidgetItem(f"Page {i + 1}")
                self.thumb_list.addItem(item)

        if total > 50:
            for i in range(50, total):
                item = QListWidgetItem(f"Page {i + 1}")
                self.thumb_list.addItem(item)

        self.thumb_list.setCurrentRow(0)
        self.thumb_list.blockSignals(False)

    def _on_thumbnail_clicked(self, row):
        if row >= 0 and row != self.current_page_index:
            self.current_page_index = row
            self.spin_page.blockSignals(True)
            self.spin_page.setValue(row + 1)
            self.spin_page.blockSignals(False)
            self._render_current_page()

    def _on_spin_page_changed(self, val):
        target = val - 1
        if target != self.current_page_index:
            self.current_page_index = target
            self.thumb_list.blockSignals(True)
            self.thumb_list.setCurrentRow(target)
            self.thumb_list.blockSignals(False)
            self._render_current_page()

    def _goto_first(self):
        if self.current_doc and self.current_page_index != 0:
            self.spin_page.setValue(1)

    def _goto_prev(self):
        if self.current_doc and self.current_page_index > 0:
            self.spin_page.setValue(self.current_page_index)

    def _goto_next(self):
        if self.current_doc and self.current_page_index < self.current_doc.page_count - 1:
            self.spin_page.setValue(self.current_page_index + 2)

    def _goto_last(self):
        if self.current_doc:
            self.spin_page.setValue(self.current_doc.page_count)

    def _zoom_in(self):
        self.zoom_factor = min(4.0, self.zoom_factor * 1.25)
        self._update_zoom_label()
        self._render_current_page()

    def _zoom_out(self):
        self.zoom_factor = max(0.2, self.zoom_factor / 1.25)
        self._update_zoom_label()
        self._render_current_page()

    def _zoom_100(self):
        self.zoom_factor = 1.0
        self._update_zoom_label()
        self._render_current_page()

    def _fit_width(self):
        if not self.current_doc:
            return
        pw, _ = self.current_doc.get_page_size(self.current_page_index)
        view_w = max(100, self.scroll_area.viewport().width() - 60)
        self.zoom_factor = max(0.2, min(4.0, view_w / pw))
        self._update_zoom_label()
        self._render_current_page()

    def _fit_page(self):
        if not self.current_doc:
            return
        pw, ph = self.current_doc.get_page_size(self.current_page_index)
        view_w = max(100, self.scroll_area.viewport().width() - 60)
        view_h = max(100, self.scroll_area.viewport().height() - 60)
        self.zoom_factor = max(0.2, min(4.0, min(view_w / pw, view_h / ph)))
        self._update_zoom_label()
        self._render_current_page()

    def _update_zoom_label(self):
        self.lbl_zoom.setText(f" {int(self.zoom_factor * 100)}% ")

    def _render_current_page(self):
        if not self.current_doc:
            self.canvas.set_page_image(None)
            return

        t0 = time.perf_counter()
        img = self.current_doc.render_page(self.current_page_index, scale=self.zoom_factor)
        t_ms = (time.perf_counter() - t0) * 1000

        self.canvas.set_page_image(img, rotation=self.current_rotation)
        pw, ph = self.current_doc.get_page_size(self.current_page_index)
        self.status_info_label.setText(
            f"Page: {pw:.0f}x{ph:.0f} pt | Render: {img.width}x{img.height} px ({t_ms:.1f} ms)"
        )

    def _export_png(self):
        if not self.current_doc:
            return
        out_path, _ = QFileDialog.getSaveFileName(
            self, "Export Page as PNG", f"page_{self.current_page_index + 1}.png", "PNG Image (*.png)"
        )
        if out_path:
            img = self.current_doc.render_page(self.current_page_index, scale=2.0)
            img.save(out_path)
            QMessageBox.information(self, "Export Successful", f"Saved high-res image to:\n{out_path}")

    def _print_doc(self):
        if not self.current_doc:
            return
        printer = QPrinter(QPrinter.PrinterMode.HighResolution)
        dialog = QPrintDialog(printer, self)
        if dialog.exec() == QPrintDialog.DialogCode.Accepted:
            painter = QPainter(printer)
            img = self.current_doc.render_page(self.current_page_index, scale=2.0)
            data = img.tobytes("raw", "RGBA")
            qimg = QImage(data, img.width, img.height, QImage.Format.Format_RGBA8888)
            pix = QPixmap.fromImage(qimg)
            target_rect = printer.pageLayout().paintRectPixels(printer.resolution())
            scaled_pix = pix.scaled(
                target_rect.width(), target_rect.height(),
                Qt.AspectRatioMode.KeepAspectRatio, Qt.TransformationMode.SmoothTransformation
            )
            painter.drawPixmap(0, 0, scaled_pix)
            painter.end()

    def wheelEvent(self, event: QWheelEvent):
        if event.modifiers() == Qt.KeyboardModifier.ControlModifier:
            delta = event.angleDelta().y()
            if delta > 0:
                self._zoom_in()
            elif delta < 0:
                self._zoom_out()
            event.accept()
        else:
            super().wheelEvent(event)

    def closeEvent(self, event):
        if self.current_doc:
            self.current_doc.close()
            self.current_doc = None
        super().closeEvent(event)


def main():
    # High-DPI support
    os.environ["QT_AUTO_SCREEN_SCALE_FACTOR"] = "1"
    app = QApplication(sys.argv)
    app.setStyle("Fusion")

    initial_pdf = None
    if len(sys.argv) > 1:
        initial_pdf = sys.argv[1]

    win = XfaViewerWindow(initial_pdf)
    win.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    main()
