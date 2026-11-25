// Turning what the user typed into a URL. Pure.

const SCHEME = /^[a-z][a-z0-9+.-]*:/i
/** Schemes the browser will navigate to from user input or a restored session. */
const ALLOWED = new Set(['http:', 'https:', 'file:', 'about:', 'view-source:', 'data:', 'blob:'])

/** The host name part of scheme-less input, lower-cased, without userinfo or port. */
function hostName(text: string): string {
  const host = text.split(/[/?#]/)[0]!
  // Userinfo may not contain ":" here: "mailto:a@b.com" is not a host.
  return host.replace(/:\d+$/, '').replace(/^[^@:]*@/, '').toLowerCase()
}

function looksLikeHost(text: string): boolean {
  const name = hostName(text)
  if (name === 'localhost') return true
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(name)) return true
  if (/^\[[0-9a-f:]+\]$/i.test(name)) return true
  // Unicode letters so that international names ("blåbær.no") are hosts too.
  return /^([\p{L}\p{N}-]+\.)+\p{L}[\p{L}\p{N}-]+$/u.test(name)
}

function isLocal(text: string): boolean {
  const name = hostName(text)
  return name === 'localhost' || /^\d{1,3}(\.\d{1,3}){3}$/.test(name) || name.startsWith('[')
}

/** Resolve address-bar input to a URL: a URL as typed, a bare host, or a search. */
export function resolveInput(input: string, search: string): string {
  const text = input.trim()
  if (!text) return 'about:blank'
  if (!/\s/.test(text)) {
    // "localhost:3000" parses as a scheme, so test for a host first.
    if (looksLikeHost(text)) return (isLocal(text) ? 'http://' : 'https://') + text
    if (SCHEME.test(text) && isNavigable(text)) return text
  }
  // A lone surrogate (half an emoji from a bad paste) makes encodeURIComponent throw.
  const query = encodeURIComponent(
    text.replace(/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, '�'),
  )
  // A function, so "$&" and friends in the replacement are never interpreted.
  return search.includes('%s') ? search.replace('%s', () => query) : search + query
}

/** Whether a URL coming from web content (pop-up, link, image) may open in a tab. */
export function isWebUrl(url: string): boolean {
  return /^https?:\/\//i.test(url) && isNavigable(url)
}

/** Whether the browser may load this URL in a tab. Blocks javascript: and friends. */
export function isNavigable(url: string): boolean {
  try {
    return ALLOWED.has(new URL(url).protocol)
  } catch {
    return false
  }
}

/** Short form for the bar: host plus path, without scheme or "www.". */
export function displayUrl(url: string): string {
  if (!url || url === 'about:blank') return ''
  try {
    const u = new URL(url)
    if (u.protocol !== 'http:' && u.protocol !== 'https:') return url
    const rest = u.pathname === '/' && !u.search && !u.hash ? '' : u.pathname + u.search + u.hash
    return u.host.replace(/^www\./, '') + rest
  } catch {
    return url
  }
}
