# PDF Reader MCP Extension for Zed

A Model Context Protocol (MCP) server extension that allows Zed's AI assistant to read and extract text from PDF files.

## Features

- **📖 PDF Text Extraction**: Extract full text content from PDF documents
- **📊 PDF Metadata**: Get detailed information about PDF files (page count, file size, author, etc.)
- **📄 Page Range Support**: Read specific pages or page ranges from PDFs
- **🛡️ Error Handling**: Graceful handling of corrupted or inaccessible files

## Installation

1. Open Zed
2. Open the Command Palette (`Cmd+Shift+P` on Mac, `Ctrl+Shift+P` on Linux/Windows)
3. Run `zed: extensions`
4. Search for "PDF Reader MCP"
5. Click "Install"

## Usage

Once installed, you can use the PDF reading capabilities directly in Zed's AI chat:

### Basic Usage

```
Please read the PDF file at /path/to/document.pdf and summarize its contents.
```

```
Extract text from the PDF at ~/Documents/report.pdf
```

### Get PDF Information

```
Can you tell me about the PDF file at /Users/username/research.pdf?
```

### Read Specific Pages

```
Read pages 1-3 from the PDF at /path/to/presentation.pdf
```

```
Extract text from page 5 of ~/Documents/manual.pdf
```

## Available Tools

The extension provides two MCP tools:

### `read_pdf`
- **Description**: Extract text content from a PDF file
- **Parameters**:
  - `file_path` (required): Path to the PDF file
  - `page_range` (optional): Page range like "1-5", "3", or "all" (default: "all")

### `get_pdf_info`
- **Description**: Get metadata and information about a PDF file
- **Parameters**:
  - `file_path` (required): Path to the PDF file

## Requirements

- Node.js (automatically handled by the extension)
- Access to PDF files on your local filesystem

## Troubleshooting

### Extension Not Working

1. Check that the extension shows a green indicator in Agent Panel Settings
2. Restart Zed completely
3. Check Zed logs: `Cmd+Shift+P` → `zed: open logs`

### Permission Issues

Make sure Zed has permission to access the PDF files you're trying to read. Use absolute paths for best results.

### Supported PDF Types

This extension works with most standard PDF files. Some heavily encrypted or corrupted PDFs may not be readable.

## Examples

### Summarize a Research Paper
```
I have a research paper at ~/Downloads/machine_learning_paper.pdf. Can you read it and give me a summary of the key findings?
```

### Extract Specific Information
```
Please read the PDF at /Users/me/contract.pdf and tell me what the payment terms are.
```

### Get Document Details
```
Can you get information about the PDF file at ~/Documents/presentation.pdf? I need to know how many pages it has.
```

## Privacy

This extension processes PDF files locally on your machine. No PDF content is sent to external servers beyond what you explicitly share with Zed's AI assistant.

## Contributing

Found a bug or want to contribute? Visit our [GitHub repository](https://github.com/your-username/pdf-reader-mcp).

## License

MIT License - see LICENSE file for details.