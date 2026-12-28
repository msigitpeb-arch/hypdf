export type ToolId =
  | 'merge'
  | 'split'
  | 'extract'
  | 'delete'
  | 'organize'
  | 'compress'
  | 'ocr'
  | 'crop'
  | 'edit'
  | 'sign'
  | 'numbers'
  | 'header'
  | 'watermark'
  | 'images'
  | 'export'
  | 'protect'
  | 'unlock'
  | 'multi'
  | 'workflow';

export interface ToolTakes {
  kind: 'pdf' | 'image' | 'locked';
  many: boolean;
}

export interface Tool {
  id: ToolId;
  name: string;
  icon: string;
  /** Shown on the card. */
  summary: string;
  /** Shown on the tool's own page. */
  description: string;
  takes: ToolTakes;
}

export type CategoryId =
  | 'automate'
  | 'edit'
  | 'organize'
  | 'to-pdf'
  | 'from-pdf'
  | 'optimize'
  | 'password';

export interface Category {
  id: CategoryId;
  name: string;
  tools: Tool[];
}

export const CATEGORIES: Category[] = [
  {
    id: 'automate',
    name: 'Automate',
    tools: [
      {
        id: 'workflow',
        name: 'Workflow Builder',
        icon: 'flow-arrow',
        summary: 'Run several steps in one go',
        description: 'Line up steps, such as merge, compress and zip, and run them on any files.',
        takes: { kind: 'pdf', many: true },
      },
    ],
  },
  {
    id: 'edit',
    name: 'Edit',
    tools: [
      {
        id: 'edit',
        name: 'Edit PDF',
        icon: 'pencil-simple',
        summary: 'Change text, highlight and draw',
        description: 'Change text in its own font, add text, highlight and draw.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'sign',
        name: 'Sign PDF',
        icon: 'signature',
        summary: 'Draw, type or upload a signature',
        description: 'Place your signature on the page. It is a picture, not a digital certificate.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'numbers',
        name: 'Page Numbers',
        icon: 'hash',
        summary: 'Number all pages or only some',
        description: 'Number the pages at the top or bottom. Everything else on them stays as it is.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'header',
        name: 'Header & Footer',
        icon: 'align-top',
        summary: 'Add the same text to every page',
        description: 'Add text to the top and bottom of the pages, with the page number if you like.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'watermark',
        name: 'Watermark',
        icon: 'stamp',
        summary: 'Mark pages as draft or confidential',
        description: 'Put see-through text over the pages. What is below it stays readable.',
        takes: { kind: 'pdf', many: false },
      },
    ],
  },
  {
    id: 'organize',
    name: 'Organize Pages',
    tools: [
      {
        id: 'multi',
        name: 'PDF Multi Tool',
        icon: 'stack',
        summary: 'Merge, split and arrange in one place',
        description: 'Put pages of several PDFs in order, then save them as one file or several.',
        takes: { kind: 'pdf', many: true },
      },
      {
        id: 'merge',
        name: 'Merge PDF',
        icon: 'browsers',
        summary: 'Combine PDFs into one file',
        description: 'Combine PDFs into one file, in the order you choose.',
        takes: { kind: 'pdf', many: true },
      },
      {
        id: 'split',
        name: 'Split PDF',
        icon: 'scissors',
        summary: 'Break one PDF into parts',
        description: 'Break one PDF into several files. The original stays as it is.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'extract',
        name: 'Extract Pages',
        icon: 'squares-four',
        summary: 'Save chosen pages as a new file',
        description: 'Save the pages you choose as a new file. Click to select, Shift+click for a range.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'delete',
        name: 'Delete Pages',
        icon: 'trash',
        summary: 'Remove pages you do not need',
        description: 'Save a copy without the pages you choose. Click to select, Shift+click for a range.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'organize',
        name: 'Duplicate & Organize',
        icon: 'files',
        summary: 'Reorder, copy and rotate pages',
        description: 'Drag pages to reorder them. Click to select, Shift+click for a range.',
        takes: { kind: 'pdf', many: false },
      },
    ],
  },
  {
    id: 'to-pdf',
    name: 'Convert to PDF',
    tools: [
      {
        id: 'images',
        name: 'JPG to PDF',
        icon: 'image',
        summary: 'Turn JPG and PNG images into a PDF',
        description: 'Turn JPG and PNG images into one PDF, one image per page.',
        takes: { kind: 'image', many: true },
      },
    ],
  },
  {
    id: 'from-pdf',
    name: 'Convert from PDF',
    tools: [
      {
        id: 'export',
        name: 'PDF to JPG',
        icon: 'file-jpg',
        summary: 'Save pages as JPG or PNG images',
        description: 'Save each page as a JPG or PNG image. The PDF stays as it is.',
        takes: { kind: 'pdf', many: false },
      },
    ],
  },
  {
    id: 'optimize',
    name: 'Optimize and Adjust',
    tools: [
      {
        id: 'compress',
        name: 'Compress PDF',
        icon: 'lightning',
        summary: 'Make a file smaller',
        description: 'Make a PDF smaller, without changes or to a size you need.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'ocr',
        name: 'OCR',
        icon: 'scan',
        summary: 'Find and copy the text in scans',
        description: 'Put invisible text over scanned pages. They look exactly as before.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'crop',
        name: 'Crop PDF',
        icon: 'crop',
        summary: 'Trim the page margins',
        description: 'Trim the margins. The content outside the frame is hidden, not erased.',
        takes: { kind: 'pdf', many: false },
      },
    ],
  },
  {
    id: 'password',
    name: 'Password',
    tools: [
      {
        id: 'protect',
        name: 'Protect PDF',
        icon: 'lock-simple',
        summary: 'Set a password to open a PDF',
        description: 'Save a copy that opens only with your password. The original stays as it is.',
        takes: { kind: 'pdf', many: false },
      },
      {
        id: 'unlock',
        name: 'Unlock PDF',
        icon: 'lock-simple-open',
        summary: 'Remove a password you know',
        description: 'Save a copy that opens without a password. The original stays locked.',
        takes: { kind: 'locked', many: false },
      },
    ],
  },
];

export const TOOLS = new Map(
  CATEGORIES.flatMap(({ tools }) => tools).map((tool) => [tool.id, tool]),
);

const TOOL_CATEGORIES = new Map<ToolId, CategoryId>(
  CATEGORIES.flatMap(({ id, tools }) => tools.map((tool) => [tool.id, id])),
);

export function toolCategory(id: ToolId): CategoryId {
  return TOOL_CATEGORIES.get(id) ?? 'edit';
}

export function findTool(id: ToolId): Tool {
  const tool = TOOLS.get(id);
  if (!tool) throw new Error(`unknown tool ${id}`);
  return tool;
}

export function searchTools(query: string): Category[] {
  const wanted = query.trim().toLowerCase();
  return CATEGORIES.map((category) => ({
    ...category,
    tools: category.tools.filter((tool) => `${tool.name} ${tool.summary}`.toLowerCase().includes(wanted)),
  })).filter(({ tools }) => tools.length > 0);
}
