import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { satteri } from '@astrojs/markdown-satteri';

const base = process.env.DOCS_BASE ?? '/tauri-wasm';
const prefix = base.endsWith('/') ? base.slice(0, -1) : base;

function withBase(value) {
  if (typeof value !== 'string' || !value.startsWith('/') || value.startsWith(`${prefix}/`) || value === prefix) {
    return value;
  }
  return prefix + value;
}

/** Root-absolute markdown links skip Astro's base. Prefix them. */
function docsBasePlugin() {
  const visit = (node, ctx) => {
    if (node.properties) {
      for (const key of ['href', 'src']) {
        const next = withBase(node.properties[key]);
        if (next !== node.properties[key]) ctx.setProperty(node, key, next);
      }
    }
    for (const attr of node.attributes || []) {
      if (attr.type !== 'mdxJsxAttribute') continue;
      if (attr.name !== 'href' && attr.name !== 'src') continue;
      const next = withBase(attr.value);
      if (next !== attr.value) ctx.setAttribute(node, attr.name, next);
    }
  };
  return {
    name: 'docs-base',
    element: { filter: ['a', 'img', 'link', 'script', 'source'], visit },
    mdxJsxFlowElement: { filter: ['a', 'img', 'LinkCard'], visit },
    mdxJsxTextElement: { filter: ['a', 'img', 'LinkCard'], visit },
  };
}

export default defineConfig({
  site: 'https://p1mo.github.io',
  base,
  markdown: {
    processor: satteri({ hastPlugins: [docsBasePlugin()] }),
  },
  integrations: [
    starlight({
      title: 'tauri-wasm',
      description: 'Pure Rust bindings for the Tauri 2.13 webview API and plugins.',
      logo: { src: './src/assets/mark.svg', replacesTitle: false },
      favicon: '/favicon.svg',
      social: [
        { icon: 'github', label: 'GitHub', href: 'https://github.com/p1mo/tauri-wasm' },
      ],
      customCss: ['./src/styles/custom.css'],
      components: {
        Search: './src/components/Search.astro',
        Hero: './src/components/Hero.astro',
        PageTitle: './src/components/PageTitle.astro',
      },
      pagefind: false,
      expressiveCode: {
        themes: ['github-dark-default', 'github-light-default'],
        styleOverrides: { borderRadius: '0.7rem', borderColor: 'var(--sl-color-hairline-light)', codeFontFamily: 'var(--sl-font-mono)', codeFontSize: '0.84rem' },
      },
      head: [
        { tag: 'link', attrs: { rel: 'preconnect', href: 'https://fonts.googleapis.com' } },
        { tag: 'link', attrs: { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: true } },
        {
          tag: 'link',
          attrs: {
            rel: 'stylesheet',
            href: 'https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400;500&family=Instrument+Sans:wght@400;500;600&display=swap',
          },
        },
      ],
      editLink: {
        baseUrl: 'https://github.com/p1mo/tauri-wasm/edit/main/docs/',
      },
      sidebar: [
        {
          label: 'Guide',
          items: [
            { label: 'Overview', slug: '' },
            { label: 'Install', slug: 'start' },
            { label: 'IPC', slug: 'ipc' },
            { label: 'Testing', slug: 'testing' },
            { label: 'Migrate', slug: 'migrate' },
          ],
        },
        { label: 'API', items: [{ autogenerate: { directory: 'api' } }] },
        { label: 'Plugins', items: [{ autogenerate: { directory: 'plugins' } }] },
      ],
    }),
  ],
});
