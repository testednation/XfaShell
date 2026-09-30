"""
XFA PDF Rendering Engine using Chromium PDFium with V8 and XFA support.
"""

import os
import sys
import ctypes
from ctypes import (
    c_void_p, c_int, c_char_p, c_double, c_float,
    POINTER, Structure, byref, c_uint, c_ulong
)
from PIL import Image
import numpy as np

# Locate pdfium.dll
DLL_DIR = os.path.dirname(os.path.abspath(__file__))
PDFIUM_DLL_PATH = os.path.join(DLL_DIR, "pdfium.dll")
if not os.path.exists(PDFIUM_DLL_PATH):
    PDFIUM_DLL_PATH = os.path.join(os.path.dirname(DLL_DIR), "pdfium_v8", "bin", "pdfium.dll")

class FPDF_LIBRARY_CONFIG(Structure):
    _fields_ = [
        ('version', c_int),
        ('m_pUserFontPaths', c_void_p),
        ('m_pIsolate', c_void_p),
        ('m_v8EmbedderSlot', c_uint),
        ('m_pPlatform', c_void_p)
    ]

class IPDF_JSPLATFORM(Structure):
    _fields_ = [('version', c_int)] + [(f'pad_{i}', c_void_p) for i in range(12)]

class FPDF_FORMFILLINFO(Structure):
    _fields_ = [
        ('version', c_int),
        ('Release', c_void_p),
        ('FFI_Invalidate', c_void_p),
        ('FFI_OutputSelectedRect', c_void_p),
        ('FFI_SetCursor', c_void_p),
        ('FFI_SetTimer', c_void_p),
        ('FFI_KillTimer', c_void_p),
        ('FFI_GetLocalTime', c_void_p),
        ('FFI_OnChange', c_void_p),
        ('FFI_GetPage', c_void_p),
        ('FFI_GetCurrentPage', c_void_p),
        ('FFI_GetRotation', c_void_p),
        ('FFI_ExecuteNamedAction', c_void_p),
        ('FFI_SetTextFieldFocus', c_void_p),
        ('FFI_DoURIAction', c_void_p),
        ('FFI_DoGoToAction', c_void_p),
        ('m_pJsPlatform', POINTER(IPDF_JSPLATFORM)),
        ('xfa_disabled', c_int)
    ] + [(f'extra_{i}', c_void_p) for i in range(17)]

class Engine:
    _instance = None

    def __init__(self):
        if not os.path.exists(PDFIUM_DLL_PATH):
            raise FileNotFoundError(f"PDFium DLL not found at: {PDFIUM_DLL_PATH}")

        # Add directory to DLL search path
        if hasattr(os, 'add_dll_directory'):
            os.add_dll_directory(os.path.dirname(PDFIUM_DLL_PATH))

        self.dll = ctypes.CDLL(PDFIUM_DLL_PATH)
        self._setup_prototypes()
        self._init_library()

    def _setup_prototypes(self):
        d = self.dll
        d.FPDF_InitLibraryWithConfig.restype = None
        d.FPDF_InitLibraryWithConfig.argtypes = [POINTER(FPDF_LIBRARY_CONFIG)]

        d.FPDF_DestroyLibrary.restype = None
        d.FPDF_DestroyLibrary.argtypes = []

        d.FPDF_LoadDocument.restype = c_void_p
        d.FPDF_LoadDocument.argtypes = [c_char_p, c_char_p]

        d.FPDF_LoadMemDocument.restype = c_void_p
        d.FPDF_LoadMemDocument.argtypes = [c_void_p, c_int, c_char_p]

        d.FPDF_CloseDocument.restype = None
        d.FPDF_CloseDocument.argtypes = [c_void_p]

        d.FPDF_GetFormType.restype = c_int
        d.FPDF_GetFormType.argtypes = [c_void_p]

        d.FPDF_LoadXFA.restype = c_int
        d.FPDF_LoadXFA.argtypes = [c_void_p]

        d.FPDFDOC_InitFormFillEnvironment.restype = c_void_p
        d.FPDFDOC_InitFormFillEnvironment.argtypes = [c_void_p, POINTER(FPDF_FORMFILLINFO)]

        d.FPDFDOC_ExitFormFillEnvironment.restype = None
        d.FPDFDOC_ExitFormFillEnvironment.argtypes = [c_void_p]

        d.FPDF_GetPageCount.restype = c_int
        d.FPDF_GetPageCount.argtypes = [c_void_p]

        d.FPDF_LoadPage.restype = c_void_p
        d.FPDF_LoadPage.argtypes = [c_void_p, c_int]

        d.FPDF_ClosePage.restype = None
        d.FPDF_ClosePage.argtypes = [c_void_p]

        d.FPDF_GetPageWidth.restype = c_double
        d.FPDF_GetPageWidth.argtypes = [c_void_p]

        d.FPDF_GetPageHeight.restype = c_double
        d.FPDF_GetPageHeight.argtypes = [c_void_p]

        d.FPDFBitmap_Create.restype = c_void_p
        d.FPDFBitmap_Create.argtypes = [c_int, c_int, c_int]

        d.FPDFBitmap_FillRect.restype = None
        d.FPDFBitmap_FillRect.argtypes = [c_void_p, c_int, c_int, c_int, c_int, c_ulong]

        d.FPDF_RenderPageBitmap.restype = None
        d.FPDF_RenderPageBitmap.argtypes = [c_void_p, c_void_p, c_int, c_int, c_int, c_int, c_int, c_int]

        d.FPDF_FFLDraw.restype = None
        d.FPDF_FFLDraw.argtypes = [c_void_p, c_void_p, c_void_p, c_int, c_int, c_int, c_int, c_int, c_int]

        d.FPDFBitmap_GetBuffer.restype = c_void_p
        d.FPDFBitmap_GetBuffer.argtypes = [c_void_p]

        d.FPDFBitmap_GetStride.restype = c_int
        d.FPDFBitmap_GetStride.argtypes = [c_void_p]

        d.FPDFBitmap_Destroy.restype = None
        d.FPDFBitmap_Destroy.argtypes = [c_void_p]

        d.FORM_OnAfterLoadPage.restype = None
        d.FORM_OnAfterLoadPage.argtypes = [c_void_p, c_void_p]

        d.FORM_DoDocumentJSAction.restype = None
        d.FORM_DoDocumentJSAction.argtypes = [c_void_p]

        d.FORM_DoDocumentOpenAction.restype = None
        d.FORM_DoDocumentOpenAction.argtypes = [c_void_p]

    def _init_library(self):
        cfg = FPDF_LIBRARY_CONFIG(2, None, None, 0, None)
        self.dll.FPDF_InitLibraryWithConfig(byref(cfg))

    @classmethod
    def get(cls):
        if cls._instance is None:
            cls._instance = Engine()
        return cls._instance


class XfaDocument:
    def __init__(self, file_path_or_bytes):
        self.engine = Engine.get()
        self.d = self.engine.dll
        self.doc = None
        self.form = None
        self.is_xfa = False
        self.page_count = 0
        self._data_keepalive = None
        self._js_plat = None
        self._ffi = None
        self._open(file_path_or_bytes)

    def _open(self, target):
        if isinstance(target, (str, bytes, os.PathLike)) and os.path.exists(target):
            with open(target, 'rb') as f:
                data = f.read()
        elif isinstance(target, (bytes, bytearray)):
            data = bytes(target)
        else:
            raise ValueError(f"Invalid input: {target}")

        self._data_keepalive = (ctypes.c_char * len(data)).from_buffer_copy(data)
        self.doc = self.d.FPDF_LoadMemDocument(self._data_keepalive, len(data), None)
        if not self.doc:
            raise RuntimeError("Failed to load PDF document")

        form_type = self.d.FPDF_GetFormType(self.doc)
        # 0: None, 1: AcroForm, 2: XFA Full, 3: XFA Foreground
        self.is_xfa = (form_type in (2, 3)) or (b'/XFA' in data[:2048] or b'<template' in data)

        self._js_plat = IPDF_JSPLATFORM(version=1)
        self._ffi = FPDF_FORMFILLINFO(version=2, m_pJsPlatform=ctypes.pointer(self._js_plat))
        self.form = self.d.FPDFDOC_InitFormFillEnvironment(self.doc, byref(self._ffi))

        if self.is_xfa:
            self.d.FPDF_LoadXFA(self.doc)

        if self.form:
            self.d.FORM_DoDocumentJSAction(self.form)
            self.d.FORM_DoDocumentOpenAction(self.form)

        self.page_count = max(1, self.d.FPDF_GetPageCount(self.doc))

    def get_page_size(self, page_index=0):
        if page_index < 0 or page_index >= self.page_count:
            return 612.0, 792.0
        page = self.d.FPDF_LoadPage(self.doc, page_index)
        if not page:
            return 612.0, 792.0
        try:
            w = self.d.FPDF_GetPageWidth(page)
            h = self.d.FPDF_GetPageHeight(page)
            return float(w), float(h)
        finally:
            self.d.FPDF_ClosePage(page)

    def render_page(self, page_index=0, scale=1.0, max_dimension=None):
        """Render a page to a PIL Image (RGBA)."""
        if page_index < 0 or page_index >= self.page_count:
            raise IndexError("Page index out of range")

        page = self.d.FPDF_LoadPage(self.doc, page_index)
        if not page:
            raise RuntimeError(f"Failed to load page {page_index}")

        try:
            pw = self.d.FPDF_GetPageWidth(page)
            ph = self.d.FPDF_GetPageHeight(page)

            if max_dimension is not None:
                scale = max_dimension / max(pw, ph)

            w = max(1, int(round(pw * scale)))
            h = max(1, int(round(ph * scale)))

            if self.form:
                self.d.FORM_OnAfterLoadPage(page, self.form)

            bitmap = self.d.FPDFBitmap_Create(w, h, 0)
            self.d.FPDFBitmap_FillRect(bitmap, 0, 0, w, h, 0xFFFFFFFF)

            # Render base PDF objects
            self.d.FPDF_RenderPageBitmap(bitmap, page, 0, 0, w, h, 0, 0)

            # Render XFA and form fields
            if self.form:
                self.d.FPDF_FFLDraw(self.form, bitmap, page, 0, 0, w, h, 0, 0)

            stride = self.d.FPDFBitmap_GetStride(bitmap)
            buf = self.d.FPDFBitmap_GetBuffer(bitmap)

            arr = np.ctypeslib.as_array((ctypes.c_uint8 * (h * stride)).from_address(buf))
            arr = arr.reshape((h, stride))[:, :w * 4].reshape((h, w, 4))
            # Convert BGRA -> RGBA
            img = Image.fromarray(arr[:, :, [2, 1, 0, 3]], mode="RGBA")
            self.d.FPDFBitmap_Destroy(bitmap)
            return img
        finally:
            self.d.FPDF_ClosePage(page)

    def close(self):
        if self.form:
            try:
                self.d.FPDFDOC_ExitFormFillEnvironment(self.form)
            except:
                pass
            self.form = None
        if self.doc:
            try:
                self.d.FPDF_CloseDocument(self.doc)
            except:
                pass
            self.doc = None
        self._data_keepalive = None

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        self.close()
