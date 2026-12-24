import type { Metadata } from 'next';
import type { FC } from 'react';
import {
  PiAppleLogo,
  PiBrain,
  PiCode,
  PiLinuxLogo,
  PiPuzzlePiece,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';

import { SiJetbrains } from 'react-icons/si';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download the open-api CLI for macOS, Windows, and Linux, or install the VS Code and Zed extensions.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = 'https://github.com/hieudoanm/open.api';
const RELEASES = `${GITHUB}/releases/latest/download`;
const RELEASE_PAGE = `${GITHUB}/releases/latest`;
const INSTALL_SH = `curl -fsSL ${GITHUB}/raw/master/scripts/install.sh`;

const CLI: DownloadCell[] = [
  {
    name: 'macOS',
    icon: PiAppleLogo,
    desc: 'Apple Silicon (M1 and later) and Intel Macs.',
    assets: [
      {
        label: 'Apple Silicon',
        href: `${RELEASES}/cli-open-api-aarch64-apple-darwin`,
      },
      { label: 'Intel', href: `${RELEASES}/cli-open-api-x86_64-apple-darwin` },
    ],
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 GNU/Linux distributions.',
    assets: [
      {
        label: 'x86_64',
        href: `${RELEASES}/cli-open-api-x86_64-unknown-linux-gnu`,
      },
      {
        label: 'ARM64',
        href: `${RELEASES}/cli-open-api-aarch64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Windows 10/11, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/cli-open-api-x86_64-pc-windows-msvc.exe`,
      },
      {
        label: 'ARM64 (.exe)',
        href: `${RELEASES}/cli-open-api-aarch64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const EDITOR_EXT: DownloadCell[] = [
  {
    name: 'VS Code',
    icon: PiCode,
    desc: 'Visual Studio Code extension.',
    assets: [
      {
        label: 'VS Code (.vsix)',
        href: `${RELEASES}/extension-vscode-open-api.vsix`,
      },
    ],
  },
  {
    name: 'Zed',
    icon: PiTerminal,
    desc: 'Zed editor extension.',
    assets: [
      {
        label: 'Zed (.tar.gz)',
        href: `${RELEASES}/extension-zed-open-api.tar.gz`,
      },
    ],
  },
  {
    name: 'JetBrains',
    icon: SiJetbrains,
    desc: 'IntelliJ Platform plugin for JetBrains IDEs.',
    assets: [
      {
        label: 'JetBrains (.zip)',
        href: `${RELEASES}/extension-jetbrains-open-api.zip`,
      },
    ],
  },
];

const MODELS: DownloadCell[] = [];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download open.api"
    tagline="Prebuilt binaries for every desktop platform, plus editor extensions."
    releaseUrl={RELEASE_PAGE}
    sections={[
      { icon: PiTerminal, title: 'CLI', cells: CLI, dropdown: true },
      { icon: PiPuzzlePiece, title: 'Editors Extensions', cells: EDITOR_EXT },
      ...(MODELS.length > 0
        ? [{ icon: PiBrain, title: 'Models', cells: MODELS }]
        : []),
    ]}
    panels={[
      {
        icon: PiTerminal,
        title: 'Install script',
        body: (
          <>
            Picks the right binary for your platform and installs it to{' '}
            <code>~/.local/bin</code>. Also installs the VS Code extension with{' '}
            <code>--vscode</code>.
          </>
        ),
        command: INSTALL_SH,
      },
    ]}
  />
);

export default Downloads;
