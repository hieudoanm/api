import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('open-api-theme');if(!t){t='open-api-light';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const GITHUB = 'https://github.com/hieudoanm/open.api';
const LOGO =
  process.env.NODE_ENV === 'production' ? '/open.api/logo.svg' : '/logo.svg';
const NAV_LINKS = [
  { label: 'Features', href: '/#features' },
  { label: 'Formats', href: '/#formats' },
  { label: 'Quickstart', href: '/#quickstart' },
  { label: 'Apps', href: '/app/' },
  { label: 'Docs', href: '/docs/' },
  { label: 'Downloads', href: '/downloads/' },
];

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/open.api/'),
  title: {
    default: 'open.api — OpenAPI to API client collections',
    template: '%s — open.api',
  },
  description:
    'Convert OpenAPI 3.x specs into ready-to-use collections for Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya and curl — one Rust CLI, no cloud, no accounts.',
  keywords: [
    'OpenAPI',
    'Postman',
    'Bruno',
    'Insomnia',
    'Hoppscotch',
    'REST Client',
    'API client',
    'collection converter',
    'Rust',
    'CLI',
  ],
  authors: [{ name: 'hieudoan', url: 'https://github.com/hieudoanm/open.api' }],
  category: 'software',
  openGraph: {
    siteName: 'open.api',
    type: 'website',
    title: 'open.api — OpenAPI to API client collections',
    description:
      'Turn any OpenAPI 3.x spec into Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya or curl collections — one Rust CLI.',
    url: 'https://hieudoanm.github.io/open.api/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'open.api',
      url: 'https://hieudoanm.github.io/open.api/',
      description:
        'Convert OpenAPI 3.x specs into ready-to-use collections for Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya and curl — one Rust CLI, no cloud, no accounts.',
    },
    {
      '@type': 'SoftwareApplication',
      name: 'open.api',
      applicationCategory: 'DeveloperApplication',
      description:
        'Convert OpenAPI 3.x specs into ready-to-use collections for Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya and curl — one Rust CLI, no cloud, no accounts.',
      url: 'https://hieudoanm.github.io/open.api/',
      codeRepository: 'https://github.com/hieudoanm/open.api',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="open-api-light"
    suppressHydrationWarning
    className={`scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}>
    <body className="bg-base-100 text-base-content m-0 leading-relaxed">
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <Navbar
        name="open.api"
        logoSrc={LOGO}
        links={NAV_LINKS}
        githubUrl={GITHUB}
      />
      {children}
      <Footer
        name="open.api"
        tagline="OpenAPI to API client collections · Rust · MIT"
        githubUrl={GITHUB}
      />
    </body>
  </html>
);

export default RootLayout;
