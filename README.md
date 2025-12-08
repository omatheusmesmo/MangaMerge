# MangaMerge

A command-line tool for combining or merging individual manga chapter PDFs into larger, volume-based PDF files.

## What it does

This tool is designed to simplify the process of organizing manga chapters. It takes a directory of individual chapter PDF files, sorts them numerically based on their filenames, and then merges them into one or more "volume" files.

To avoid creating excessively large files, the tool will automatically create a new volume file when the current one reaches a size of approximately 190MB.

## Usage

To use MangaMerge, you need to provide the path to the directory containing your manga chapter PDFs.

```bash
manga_merger --input-dir /path/to/your/chapters
```

Or using the short flag:

```bash
manga_merger -i /path/to/your/chapters
```

The tool will create a new directory named `merged_chapters` inside your specified input directory. The merged PDF volumes will be saved there.

### Example

If your directory structure is:

```
/home/user/my-manga/
├── chapter-01.pdf
├── chapter-02.pdf
├── chapter-03.pdf
└── chapter-04.pdf
```

You would run:

```bash
manga_merger -i /home/user/my-manga
```

The output will be saved in:

```
/home/user/my-manga/merged_chapters/
└── chapter-01 -04.pdf
```

## Building from source

You can build the project using Cargo:

```bash
git clone https://github.com/omatheusmesmo/manga_merger.git
cd manga_merger
cargo build --release
```

The executable will be located at `./target/release/manga_merger`.