import type { APIRoute } from 'astro';
import { getCollection } from 'astro:content';

function hrefFor(id: string) {
  const base = import.meta.env.BASE_URL.endsWith('/')
    ? import.meta.env.BASE_URL
    : `${import.meta.env.BASE_URL}/`;
  if (!id || id === 'index') return base;
  return `${base}${id.replace(/\/index$/, '').replace(/^\//, '')}/`;
}

export const prerender = true;

function plain(markdown: string) {
  return markdown
    .replace(/^import .*$/gm, '')
    .replace(/<\/?[A-Za-z][^>\n]*>/g, (tag) => (/^<\/?(div|h3|p|a|b|strong|span|code|Steps)\b/.test(tag) ? ' ' : tag))
    .replace(/```/g, ' ')
    .replace(/^#{1,6}\s+/gm, '')
    .replace(/\s+/g, ' ')
    .trim()
    .slice(0, 12000);
}

export const GET: APIRoute = async () => {
  const docs = await getCollection('docs');
  const pages = docs.map((doc) => {
    const text = typeof doc.body === 'string' ? plain(doc.body) : '';
    return {
      title: doc.data.title,
      description: doc.data.description ?? '',
      href: hrefFor(doc.id),
      text,
    };
  });
  return new Response(JSON.stringify(pages), {
    headers: { 'Content-Type': 'application/json; charset=utf-8' },
  });
};
