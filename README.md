<p align="left"><img src="assets/icon.png" width="96" alt="XfaShell icon"></p>

# XFA PDF Thumbnail, Preview Handler & Context Menu Viewer

A complete, high-performance Windows Shell Extension and Interactive Viewer for Adobe LiveCycle dynamic and static **XFA PDFs** (as well as standard PDFs).

Supports **Windows 11, 10, 8.1, 8, 7, Vista, and Windows XP** (both **64-bit (x64)** and **32-bit (x86)** architectures).

---

## The Problem Solved

Standard PDF readers and default Windows Explorer handlers cannot parse dynamic XFA (XML Forms Architecture) forms. When encountering an XFA PDF, they only display the static fallback page:
> *"Please wait... If this message is not eventually replaced by the proper contents of the document, your PDF viewer may not be able to display this type of document."*

This extension solves this problem completely by integrating Chromium's PDFium engine compiled with V8 and XFA support directly into:
1. **Windows Explorer Thumbnails** (`IThumbnailProvider` on Vista+ / `IExtractImage` & `IPersistFile` on Windows XP)
2. **Windows Explorer Preview Pane** (`IPreviewHandler`)
3. **Explorer Right-Click Context Menu** (`"View XFA PDF"`)

---

## Multi-Architecture & Windows XP Support

- **64-bit (x64)**: Native 64-bit COM DLL (`x64\XfaShellExtension.dll`) + 64-bit V8/XFA engine (`x64\pdfium.dll`).
- **32-bit (x86)**: Native 32-bit COM DLL (`x86\XfaShellExtension.dll`) + 32-bit V8/XFA engine (`x86\pdfium.dll`).
- **Windows XP Support**:
  - Windows XP lacks the newer Vista `IThumbnailProvider` interface.
  - This extension implements Windows XP's native **`IExtractImage`** (`{BB2E617C-0920-11D1-9A0B-00C04FC2D6C1}`) and **`IPersistFile`** (`{0000010B-0000-0000-C000-000000000046}`) COM interfaces.
  - Windows XP Explorer displays dynamic XFA thumbnails in Thumbnails / Filmstrip views.
  - Context menu item `"View XFA PDF"` is also registered under `HKEY_CLASSES_ROOT\.pdf\shell\XfaView`.
  - Supports Win32 stdcall exports (`DllGetClassObject`, `DllCanUnloadNow`, `DllRegisterServer`, `DllUnregisterServer`).

---

## Installer

The standalone Windows Setup executable is available at:
```
installer\XfaShellSetup.exe
```
- **Universal Installer**: Auto-detects 64-bit and 32-bit Windows.
- Installs Viewer, native shell extensions, context menu entries, and registers COM servers.
- Includes clean uninstallation via Windows Control Panel (Add/Remove Programs).

---

## Directory Structure

```
XfaShell/
├── installer/
│   └── XfaShellSetup.exe         # Complete GUI Installer (x64, x86, XP)
├── x64/                          # 64-bit native components
│   ├── XfaShellExtension.dll     # 64-bit Shell Extension COM DLL
│   └── pdfium.dll                # 64-bit Chromium PDFium V8/XFA engine
├── x86/                          # 32-bit native components (including XP)
│   ├── XfaShellExtension.dll     # 32-bit Shell Extension COM DLL
│   └── pdfium.dll                # 32-bit Chromium PDFium V8/XFA engine
├── dist/
│   └── XfaViewer/                # Standalone GUI Viewer application
│       ├── XfaViewer.exe
│       └── ...
├── extension/                    # Rust source code (builds both x64 & x86)
├── XfaShellSetup.iss             # Inno Setup installer script
├── install.bat                   # Portable registration script
├── uninstall.bat                 # Portable unregistration script
└── README.md
```

---

## COM Registration Details

- **Thumbnail Provider CLSID**: `{E595240A-5C73-4E39-872F-535E71BD589F}`
  - Implements: `IThumbnailProvider` (Vista+), `IExtractImage` (XP), `IPersistFile` (XP), `IInitializeWithFile`, `IInitializeWithStream`.
- **Preview Handler CLSID**: `{0C8E9C0A-0D03-4722-804A-6389920C24BF}`
  - Implements: `IPreviewHandler`, `IOleWindow`, `IPreviewHandlerVisuals`, `IInitializeWithFile`, `IInitializeWithStream`.
  - AppID: `{6d2b5079-2f0b-48dd-ab7f-97051e90b373}` (`prevhost.exe`).
- **Context Menu**: Right-click any `.pdf` -> `"View XFA PDF"`.

<!-- latest-release:start -->
## Latest release: 1.1

Released 2026-12-16. [Release notes](https://gitlab.com/ibay770/xfashell/-/releases/1.1)

Downloads:
- [XfaShellSetup.zip](https://gitlab.com/api/v4/projects/90404544/packages/generic/xfashell/1.1/XfaShellSetup.zip)

<!-- latest-release:end -->

**Mirrors:** [GitHub](https://github.com/testednation/XfaShell) · [GitLab](https://gitlab.com/ibay770/xfashell) · [GitFlic](https://gitflic.ru/project/ibay770/xfashell)
