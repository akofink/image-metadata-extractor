# Image Metadata Extractor

A comprehensive browser-based image metadata extraction tool built entirely in Rust using Yew framework. See [ROADMAP.md](./ROADMAP.md) for the planned feature roadmap.

## Project Overview

This application allows users to upload images and extract comprehensive metadata with advanced visualization, export capabilities, and privacy-focused image cleaning:

### 📋 **Metadata Extraction**
- **EXIF data**: Camera settings, timestamps, camera model, lens info, etc.
- **GPS coordinates**: Location data with Google Maps, Apple Maps, and OpenStreetMap links
- **GPS privacy controls**: Degrade coordinate precision for privacy (street, neighborhood, city, region levels)
- **One-click map links**: Copy map URLs to clipboard without opening tabs
- **Image dimensions**: Width, height, and technical specifications
- **File information**: Size, format, and basic properties
- **Categorized display**: Organized by Camera Settings, GPS, Technical, etc.
- **Comprehensive coverage**: All standard EXIF tags and values
- **Smart explanations**: Toggle-able descriptions for each metadata field
- **Auto-select on upload**: All metadata fields are selected by default
- **Batch processing**: Upload multiple files with progress tracking and navigation
- **ZIP archive support**: Extract and process entire archives of images in one upload

### 🖼️ **Image Display**
- **Smart thumbnails**: Compact 300x200px display for better page layout
- **Click-to-expand**: Full-screen modal view for detailed inspection
- **Responsive design**: Works seamlessly across different screen sizes

### 🧹 **Privacy-Safe Image Cleaning**
- **Metadata removal**: Strip ALL EXIF data, GPS, and camera information
- **Format conversion**: Convert between JPEG and PNG regardless of input format
- **Quality control**: Adjustable JPEG compression (30%-100%)
- **Binary metadata removal**: Lossless cleaning for JPEG, PNG, WebP, GIF and more
- **SVG cleaning**: Removes `<title>`, `<desc>` and `<metadata>` elements at any depth, so a cleaned SVG loses its text description
- **One-click download**: Privacy-safe images with zero metadata
- **Batch ZIP download**: Clean multiple images and download them as a single ZIP archive. Repeated filenames receive numbered suffixes so each cleaned image is included.

### 📊 **Advanced Export Capabilities**
- **Selective export**: Choose exactly which metadata fields to include
- **Multiple formats**: JSON, CSV, Text, Markdown, YAML, and XML
- **Copy to clipboard**: Instant copy for all formats without downloading files
- **Export profiles**: Save and load custom metadata selection patterns
- **Quick profiles**: Pre-configured presets for common use cases:
  - **Journalism**: Essential metadata for news and photojournalism
  - **Real Estate**: Basic info without sensitive location data
  - **Forensics**: Complete metadata for analysis and verification
  - **Privacy-Safe**: Only basic file info without identifying metadata
  - **Research/Technical**: Camera settings and technical specifications
- **Custom profiles**: Save your own selection patterns with descriptions
- **Profile management**: Load, save, and delete custom export profiles
- **File info options**: Toggle filename, size, and dimensions
- **Smart filtering**: Visual checkboxes for granular control
- **Batch combined export**: Export all loaded files in a single JSON array, CSV table, or concatenated TXT report
- **Auto-generated filenames**: Convenient downloads with descriptive names
- **Select/deselect all**: Quickly toggle entire metadata sets
- **Disabled export when empty**: Buttons stay inactive until something is selected
- **Professional formats**: YAML and XML for enterprise and research workflows

### 📱 **Enhanced User Experience**
- **Command palette**: Keyboard-driven interface for power users
- **Organized metadata**: Alphabetically sorted categories and fields
- **Stable rendering**: No more jumping sections during UI updates
- **Modular components**: Clean, maintainable component architecture
- **Professional styling**: Color-coded sections with intuitive icons
- **Dark mode support**: Automatic system theme detection and manual toggle
- **Batch navigation**: Previous/Next buttons for switching between uploaded files

### ⌨️ **Keyboard Shortcuts**
- **`Cmd/Ctrl + K`**: Open the command palette
- **`Cmd/Ctrl + O`**: Open file dialog
- **`Space`**: Expand/collapse image view
- **`?`**: Toggle explanations
- **`Cmd/Ctrl + A`**: Select all metadata
- **`Cmd/Ctrl + D`**: Deselect all metadata
- **`Cmd/Ctrl + 1`**: Export as JSON
- **`Cmd/Ctrl + 2`**: Export as CSV
- **`Cmd/Ctrl + 3`**: Export as Text
- **`Cmd/Ctrl + Shift + 1`**: Copy as JSON
- **`Cmd/Ctrl + Shift + 2`**: Copy as CSV
- **`Cmd/Ctrl + Shift + 3`**: Copy as Text

In text fields and drop-downs, `?`, `Cmd/Ctrl + A` and `Cmd/Ctrl + D` keep their normal behavior. `Space` also keeps its normal behavior on buttons and checkboxes.

### 🔍 **Forensic & Security Features**
- **SHA-256 file hashing**: Cryptographic fingerprints for file integrity verification
- **Provenance tracking**: Unique file identifiers for chain of custody
- **Duplicate detection**: Automatic identification of identical files in batch uploads
- **Visual duplicate warnings**: Clear UI alerts showing duplicate file groups
- **Privacy risk scoring**: Automatic privacy assessment with risk levels (Low, Medium, High, Critical)
- **Sensitive field detection**: Identifies GPS coordinates, camera serial numbers, owner names, and timestamps
- **Privacy warnings**: Detailed explanations of privacy risks for each sensitive metadata field
- **Metadata consistency checks**: Automatic validation of metadata integrity
  - Timestamp inconsistencies (DateTime vs DateTimeOriginal)
  - GPS reference field validation (N/S/E/W indicators)
  - Dimension field mismatches (detects resizing)
  - Incomplete metadata patterns
  - Visual warnings for detected anomalies
- **Risk-based recommendations**: Actionable guidance for protecting privacy before sharing
- **Privacy-first forensics**: All analysis performed locally in the browser
- **Export integrity**: Hash values included in metadata exports for verification

**Key Features:**
- 🔒 **Complete privacy**: Runs entirely in the browser (no server required)
- 🧹 **Metadata cleaning**: Remove all tracking data for privacy
- ⚡ **High performance**: Fast processing via WebAssembly
- 🌐 **Universal compatibility**: Works in any modern web browser
- 📱 **Responsive design**: Mobile and desktop friendly
- 🎨 **Professional UI**: Clean, intuitive interface with visual hierarchy
- 🔧 **Format flexibility**: Convert between image formats while cleaning
- 🔍 **Forensic analysis**: SHA-256 file hashing for provenance and deduplication

## Technology Stack

### Core Technologies
- **🦀 Rust**: Memory-safe systems programming language
- **🕸️ WebAssembly**: High-performance web execution
- **⚛️ Yew**: Modern React-like framework for Rust
- **📦 wasm-pack**: Rust-generated WebAssembly packaging

### Key Dependencies
- **`kamadak-exif`**: Comprehensive EXIF metadata parsing
- **`image`**: Image format support and dimension extraction
- **`serde`**: Serialization for JSON export functionality
- **`web-sys`**: Browser API bindings for file handling and canvas operations

### Architecture Benefits
- **🔧 Single Language**: Rust throughout the entire application
- **⚡ Performance**: Near-native speed via WebAssembly
- **🛡️ Safety**: Memory-safe image parsing prevents crashes
- **📦 Small Bundle**: Optimized WASM output
- **🌐 Universal**: Runs in any modern web browser
- **🧩 Modular**: Component-based architecture for maintainability

### Why This Stack?
- **Rust + WASM**: Combines safety with performance for binary data processing
- **Client-Side**: Complete privacy - no server communication required
- **Modern Web**: Leverages cutting-edge web technologies
- **Developer Experience**: Type safety and excellent tooling throughout

## Development Setup

### Prerequisites

- **Rust**: Install via [rustup.rs](https://rustup.rs/)
- **Rustfmt & Clippy**: Automatically installed via `rust-toolchain.toml` on first `cargo` run
- **wasm-pack**: Install with `cargo install wasm-pack`
- **HTTP Server**: Node.js for `npx` (recommended) or Python for `http.server`

### Getting Started

1. **Clone the repository:**
   ```bash
   git clone https://github.com/akofink/image-metadata-extractor.git
   cd image-metadata-extractor
   ```

2. **Set up development environment:**
   ```bash
   # Install pre-commit hooks for code quality
   make setup-hooks

   # Check dependencies (installs clippy/rustfmt on first run)
   make check
   ```

3. **Build and serve:**
   ```bash
   # Development build and serve
   make && make serve
   
   # Or production build
   make build-release
   ```

4. **Open in browser:**
   Navigate to `http://localhost:8000`

### Development Commands (Makefile)

The project includes a comprehensive Makefile for streamlined development:

#### **Essential Commands**
- **`make` or `make build`** - Development build (fast, with debug info)
- **`make build-release`** - Production build (optimized, smaller size)
- **`make serve`** - Start local development server on port 8000
- **`make setup-hooks`** - Install git pre-commit hooks for code quality

#### **Code Quality**
- **`make check`** - Check code compilation
- **`make test`** - Run all tests
- **`make coverage`** - Generate HTML coverage report
- **`make format`** - Format code with cargo fmt
- **`make lint`** - Run clippy linting
- **`make clean`** - Clean build artifacts

#### **Workflow Commands**
- **`make dev`** - Full development workflow (check + format + lint + build)
- **`make prod`** - Production workflow (check + test + lint + format + build-release)
- **`make help`** - Show all available commands

### Pre-commit Hooks and Quality Gate

For consistent code quality, install git pre-commit hooks:

```bash
make setup-hooks
```

This automatically runs code checks, formatting, linting, test separation checks, an enforced coverage threshold (configurable via COVERAGE_MIN, default 60%), and security/dependency policy checks (cargo-audit, cargo-deny) on every commit.

In CI, the Quality Gate workflow repeats these checks for pull requests, ensuring a consistent bar before merge.

### Project Structure

```
├── src/
│   ├── app.rs              # Main application component
│   ├── components/         # Modular UI components
│   │   ├── file_upload.rs     # File selection and processing
│   │   ├── image_display.rs   # Image viewing and file info
│   │   ├── metadata_display.rs # EXIF data with categorization
│   │   ├── image_cleaner.rs   # Privacy-safe image downloads
│   │   └── metadata_export.rs # Export functionality
│   ├── exif.rs            # EXIF metadata extraction logic
│   ├── export.rs          # CSV and text export functions
│   ├── image_cleaner.rs   # Image metadata removal via canvas
│   ├── metadata_info.rs   # Field explanations and categorization
│   ├── types.rs           # Data structures and filtering
│   ├── utils.rs           # File downloads and utilities
│   └── lib.rs             # WebAssembly exports and entry point
├── pkg/                   # Generated WebAssembly files (git-ignored)
├── index.html             # Web application entry point
├── Makefile              # Development commands and workflows
├── Cargo.toml            # Rust dependencies and configuration
├── AGENTS.md             # Development guide for contributors and AI assistants
├── CLAUDE.md             # Imports AGENTS.md for Claude Code
└── README.md             # This documentation
```

## Quick Start

1. **Clone and setup:**
   ```bash
   git clone https://github.com/akofink/image-metadata-extractor.git
   cd image-metadata-extractor
   make setup-hooks  # Install code quality hooks
   make check        # Verify toolchain and dependencies
   ```

2. **Build and serve:**
   ```bash
   make && make serve
   ```

3. **Open browser:**
   Navigate to `http://localhost:8000`

4. **Upload and explore:**
   - Upload an image using the file input
   - View extracted metadata organized by category
   - Toggle field explanations for detailed information
   - Select specific metadata fields for export
   - Download privacy-safe cleaned images
   - Export metadata in JSON, CSV, or text format

## Supported Formats

### Image Formats
- **JPEG/JPG**: Full EXIF support including GPS data
- **PNG**: Basic metadata and dimensions
- **GIF**: Dimensions and file information
- **WebP**: Modern format with metadata support

### Archive Formats
- **ZIP**: Extract and process all images from ZIP archives
- **Batch extraction**: Automatically detects and processes all image files within archives
- **Progress tracking**: Real-time progress updates during archive extraction

### Export Formats
- **JSON**: Structured data with nested objects for complex metadata
- **CSV**: Tabular format perfect for spreadsheet analysis
- **TXT**: Human-readable reports with organized sections

### Cleaned Image Formats
- **JPEG**: Adjustable quality (30%-100%) for size optimization
- **PNG**: Lossless format for maximum quality retention
- **WebP**: Modern format for smaller file sizes
- **GIF**: Basic format for simple animations or compatibility
- **Format conversion**: Input JPEG/PNG/GIF/WebP → Output JPEG/PNG/GIF/WebP

## Features in Detail

### EXIF Metadata Support
- **Camera Information**: Make, model, lens details
- **Shooting Parameters**: ISO, aperture, shutter speed, focal length
- **Timestamps**: Creation date, modification date
- **GPS Location**: Latitude, longitude with Google Maps, Apple Maps, and OpenStreetMap links
- **Technical Details**: Color space, orientation, resolution
- **Software Information**: Camera firmware, editing software
- **Organized categories**: Alphabetically sorted for consistent display

### Privacy-Safe Image Cleaning
- **Complete metadata removal**: Strips ALL EXIF data, GPS coordinates, and camera information
- **Canvas-based processing**: Uses HTML5 Canvas API for reliable metadata removal
- **Format flexibility**: Convert between JPEG and PNG during cleaning
- **Quality control**: Adjustable JPEG compression for size vs. quality balance
- **Binary metadata removal**: Lossless cleaning for JPEG, PNG, WebP, GIF and more
- **One-click downloads**: Browser-native downloads with cleaned filenames
- **Batch cleaning**: Download all uploaded images as a ZIP archive with metadata removed

### Advanced Export System
- **Granular selection**: Choose individual metadata fields with checkboxes
- **Smart filtering**: Include/exclude file info and GPS data separately
- **Multiple formats**: JSON for developers, CSV for analysis, TXT for reports
- **Export profiles**: Save and load custom metadata selection patterns for repeatable workflows
- **Quick profiles**: Instantly apply pre-configured selections for common use cases (journalism, real estate, forensics, privacy-safe, research)
- **Custom profiles**: Create and save your own selection patterns with descriptive names
- **Profile persistence**: All profiles stored locally in browser for instant access
- **Real-time preview**: See field count and selection status
- **Auto-generated filenames**: Descriptive names based on original filename
- **Select/deselect all**: Toggle all fields globally or by category
- **Disabled export when empty**: Buttons enable only when something is selected

### User Interface Excellence
- **Component architecture**: Modular, maintainable codebase
- **Responsive design**: Works seamlessly on mobile and desktop
- **Professional styling**: Color-coded sections with intuitive icons
- **Stable rendering**: Alphabetically sorted categories prevent UI jumping
- **Accessibility**: Keyboard navigation and screen reader friendly

### Performance & Privacy
- **Client-Side Only**: No data leaves your browser - complete privacy
- **Fast Processing**: Rust + WebAssembly optimization for near-native speed
- **Memory Efficient**: Handles large images smoothly without crashes
- **Instant Results**: Real-time metadata extraction and processing
- **Canvas optimization**: Efficient image processing for metadata removal

## End-to-End Testing

The project uses [Playwright](https://playwright.dev/) for cross-browser end-to-end testing.

### Running E2E Tests

**Prerequisites**:
```bash
# Install dependencies (first time only)
npm install

# Install Playwright browsers (first time only)
npx playwright install
```

**Run tests**:
```bash
# Run all tests (headless)
npm run test:e2e

# Run with UI mode (recommended for development)
npm run test:e2e:ui

# Run in headed mode (see the browser)
npm run test:e2e:headed

# Debug a specific test
npm run test:e2e:debug

# Run tests for a specific browser
npm run test:e2e:chromium
npm run test:e2e:firefox
npm run test:e2e:webkit
```

**Test Structure**:
- `tests/e2e/` - E2E test files
- `tests/e2e/fixtures/` - Test image files
- `playwright.config.ts` - Playwright configuration

**Best Practices**:
- Tests run in parallel across browsers (Chrome, Firefox, Safari, Mobile)
- Screenshots and videos captured on failure for debugging
- Web server automatically started before tests
- See [Playwright Best Practices](https://playwright.dev/docs/best-practices) for more

## Contributing

### Code Quality Standards
- All commits automatically run pre-commit hooks (install with `make setup-hooks`)
- Code must pass `cargo check`, `cargo fmt`, and `cargo clippy`
- Use the Makefile commands for consistent development workflows
- CI publishes an HTML coverage report for each pull request
- Follow the modular component architecture established in `src/components/`
- E2E tests must pass for all supported browsers

### Development Workflow
1. Install pre-commit hooks: `make setup-hooks`
2. Install E2E test dependencies: `npm install`
3. Use `make dev` for the full development workflow
4. Run E2E tests: `npm run test:e2e:ui` (recommended during development)
5. Use `make prod` before submitting pull requests
6. All changes are automatically formatted and linted on commit

The project maintains high code quality standards through automated tooling, comprehensive pre-commit checks, and end-to-end testing.