import * as vscode from 'vscode';
import { http_parse, http_prepare } from '@open-api/wasm';
import { ensureWasm } from './wasm';

const HTTP_RE = /\.(http|rest)$/i;
const ALL_REQUESTS = '(all requests)';

interface HttpRequestInfo {
  name?: string;
  method: string;
  url: string;
  headers: { name: string; value: string }[];
  body: string;
}

interface HttpFileInfo {
  requests: HttpRequestInfo[];
  variables: Record<string, string>;
}

interface PreparedRequest {
  method: string;
  url: string;
  headers: { name: string; value: string }[];
  body?: string;
  unresolved_variables: string[];
}

interface PreparedResult {
  requests: PreparedRequest[];
}

const parseFile = (source: string): HttpFileInfo =>
  JSON.parse(http_parse(source)) as HttpFileInfo;

const httpVariables = (): Record<string, string> => {
  const configured = vscode.workspace
    .getConfiguration('openApi')
    .get<Record<string, string>>('httpVariables', {});
  return configured ?? {};
};

const pickHttpFile = async (): Promise<vscode.Uri | undefined> => {
  const editor = vscode.window.activeTextEditor;
  if (
    editor?.document.uri.scheme === 'file' &&
    HTTP_RE.test(editor.document.uri.fsPath)
  ) {
    return editor.document.uri;
  }
  const picked = await vscode.window.showOpenDialog({
    canSelectMany: false,
    canSelectFolders: false,
    filters: { 'HTTP requests': ['http', 'rest'] },
    title: 'Select a .http request file',
  });
  return picked?.[0];
};

const pickRequest = async (file: HttpFileInfo): Promise<string | undefined> => {
  // Selector: request name when present, else its 1-based index (which is
  // what `select_http` understands for unnamed requests).
  const items = file.requests.map((r, i) => ({
    label: r.name ?? `request ${i + 1}`,
    selector: r.name ?? String(i + 1),
  }));
  if (items.length <= 1) return items[0]?.selector ?? '';
  const picked = await vscode.window.showQuickPick(
    [{ label: ALL_REQUESTS, selector: '' }, ...items],
    { placeHolder: 'Select the request to run' }
  );
  return picked?.selector;
};

interface RunOutcome {
  label: string;
  status?: number;
  statusText?: string;
  headers?: [string, string][];
  body?: string;
  elapsedMs?: number;
  error?: string;
  unresolved?: string[];
}

const execute = async (req: PreparedRequest): Promise<RunOutcome> => {
  const started = Date.now();
  try {
    const headers = new Headers();
    for (const h of req.headers) headers.append(h.name, h.value);
    const response = await fetch(req.url, {
      method: req.method,
      headers,
      body: req.body ?? null,
      signal: AbortSignal.timeout(30_000),
      redirect: 'follow',
    });
    const body = await response.text();
    const headerPairs: [string, string][] = [];
    response.headers.forEach((value, name) => headerPairs.push([name, value]));
    return {
      label: `${req.method} ${req.url}`,
      status: response.status,
      statusText: response.statusText,
      headers: headerPairs,
      body,
      elapsedMs: Date.now() - started,
    };
  } catch (err) {
    return {
      label: `${req.method} ${req.url}`,
      error: err instanceof Error ? err.message : String(err),
      elapsedMs: Date.now() - started,
    };
  }
};

const formatReport = (outcomes: RunOutcome[]): string =>
  outcomes
    .map((o) => {
      const lines = [`### ${o.label}`, ''];
      if (o.unresolved?.length) {
        lines.push(
          `! unresolved variables: ${o.unresolved.map((v) => `{{${v}}}`).join(', ')}`,
          ''
        );
      }
      if (o.error) {
        lines.push(`error: ${o.error}`, '');
      } else {
        lines.push(
          `→ ${o.status} ${o.statusText ?? ''} (${o.elapsedMs} ms)`,
          ...(o.headers ?? []).map(([k, v]) => `${k}: ${v}`),
          ''
        );
        if (o.body) lines.push(o.body, '');
      }
      return lines.join('\n');
    })
    .join('\n');

export const runHttp = async (): Promise<void> => {
  const uri = await pickHttpFile();
  if (!uri) return;
  const source = new TextDecoder().decode(
    await vscode.workspace.fs.readFile(uri)
  );
  ensureWasm();
  const file = parseFile(source);
  if (file.requests.length === 0) {
    vscode.window.showWarningMessage('open.api: no requests found in file');
    return;
  }
  const selector = await pickRequest(file);
  if (selector === undefined) return;

  const varsJson = JSON.stringify(httpVariables());
  const preparedJson = http_prepare(source, varsJson, selector);
  const prepared = (JSON.parse(preparedJson) as PreparedResult).requests;
  if (prepared.length === 0) {
    vscode.window.showWarningMessage(
      'open.api: request selector matched nothing'
    );
    return;
  }

  const outcomes: RunOutcome[] = [];
  for (const req of prepared) {
    const outcome = await execute(req);
    outcome.unresolved = req.unresolved_variables;
    outcomes.push(outcome);
  }

  const report = formatReport(outcomes);
  const channel = vscode.window.createOutputChannel('open-api HTTP');
  channel.clear();
  channel.appendLine(report);
  channel.show(true);

  const failed = outcomes.filter((o) => o.error).length;
  if (failed > 0) {
    vscode.window.showErrorMessage(
      `open.api: ${failed}/${outcomes.length} request(s) failed — see open-api HTTP output`
    );
  } else {
    vscode.window.showInformationMessage(
      `open.api: ran ${outcomes.length} request(s) — see open-api HTTP output`
    );
  }
};

export const registerHttp = (context: vscode.ExtensionContext): void => {
  context.subscriptions.push(
    vscode.commands.registerCommand('openApi.runHttp', runHttp)
  );
};
