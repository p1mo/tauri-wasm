import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const base = process.env.DOCS_BASE ?? '/tauri-wasm';

/** Root-absolute markdown links skip Astro's base. Prefix them. */
function rehypeDocsBase() {
  const prefix = base.endsWith('/') ? base.slice(0, -1) : base;
  return (tree) => {
    walk(tree);
  };
  function walk(node) {
    if (!node || typeof node !== 'object') return;
    if (node.type === 'element' && node.properties) {
      for (const key of ['href', 'src']) {
        const value = node.properties[key];
        if (typeof value === 'string' && value.startsWith('/') && !value.startsWith(`${prefix}/`) && value !== prefix) {
          node.properties[key] = prefix + value;
        }
      }
    }
    for (const child of node.children || []) walk(child);
  }
}

export default defineConfig({
  site: 'https://p1mo.github.io',
  base,
  markdown: {
    rehypePlugins: [rehypeDocsBase],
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
      },
      pagefind: false,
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
        { label: 'API', autogenerate: { directory: 'api' } },
        { label: 'Plugins', autogenerate: { directory: 'plugins' } },
      ],
    }),
  ],
});
