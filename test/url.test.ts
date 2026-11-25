import { describe, expect, test } from 'bun:test'
import { displayUrl, isNavigable, resolveInput } from '../src/shared/url'

const S = 'https://duckduckgo.com/?q=%s'
const r = (input: string) => resolveInput(input, S)
const searchFor = (q: string) => 'https://duckduckgo.com/?q=' + encodeURIComponent(q)

describe('resolveInput: hosts', () => {
  test('bare domains get https', () => {
    expect(r('example.com')).toBe('https://example.com')
    expect(r('sub.example.co.uk/path?x=1#y')).toBe('https://sub.example.co.uk/path?x=1#y')
    expect(r('example.com:8443/a')).toBe('https://example.com:8443/a')
    expect(r('Example.COM')).toBe('https://Example.COM')
  })

  test('local addresses get http', () => {
    expect(r('localhost')).toBe('http://localhost')
    expect(r('localhost:3000')).toBe('http://localhost:3000')
    expect(r('localhost:3000/a/b?c=d')).toBe('http://localhost:3000/a/b?c=d')
    expect(r('127.0.0.1:8080/x')).toBe('http://127.0.0.1:8080/x')
    expect(r('192.168.1.1')).toBe('http://192.168.1.1')
    expect(r('[::1]:3000')).toBe('http://[::1]:3000')
    expect(r('LOCALHOST:3000')).toBe('http://LOCALHOST:3000')
  })

  test('international domain names are hosts, not searches', () => {
    expect(r('blåbær.no')).toBe('https://blåbær.no')
    expect(r('bücher.de/katalog')).toBe('https://bücher.de/katalog')
  })

  test('surrounding whitespace is trimmed', () => {
    expect(r('  example.com \n')).toBe('https://example.com')
  })
})

describe('resolveInput: explicit URLs', () => {
  test('are returned unchanged', () => {
    expect(r('https://a.b/c')).toBe('https://a.b/c')
    expect(r('http://localhost:3000/')).toBe('http://localhost:3000/')
    expect(r('HTTPS://EXAMPLE.COM/A')).toBe('HTTPS://EXAMPLE.COM/A')
    expect(r('https://example.com/?q=a%20b#frag')).toBe('https://example.com/?q=a%20b#frag')
    expect(r('file:///tmp/x.html')).toBe('file:///tmp/x.html')
  })

  test('about: and view-source: are allowed', () => {
    expect(r('about:blank')).toBe('about:blank')
    expect(r('view-source:https://x.y')).toBe('view-source:https://x.y')
  })

  test('empty input is a blank page', () => {
    expect(r('')).toBe('about:blank')
    expect(r('   \t\n')).toBe('about:blank')
  })
})

describe('resolveInput: searches', () => {
  test('phrases and questions', () => {
    expect(r('hello world')).toBe('https://duckduckgo.com/?q=hello%20world')
    expect(r('what is rust?')).toBe('https://duckduckgo.com/?q=what%20is%20rust%3F')
  })

  test('single words and non-hosts', () => {
    expect(r('rust')).toBe(searchFor('rust'))
    expect(r('foo.bar baz')).toBe(searchFor('foo.bar baz'))
    expect(r('3.14')).toBe(searchFor('3.14'))
    expect(r('1.2.3')).toBe(searchFor('1.2.3'))
    expect(r('.com')).toBe(searchFor('.com'))
    expect(r('a..b')).toBe(searchFor('a..b'))
    expect(r('c++')).toBe(searchFor('c++'))
    expect(r('?')).toBe(searchFor('?'))
  })

  test('the query is URL-encoded, including characters special to URLs and to String.replace', () => {
    expect(r('a&b=c #d')).toBe('https://duckduckgo.com/?q=a%26b%3Dc%20%23d')
    expect(r('cost $& $1 $$')).toBe(searchFor('cost $& $1 $$'))
    expect(r('100% %s')).toBe(searchFor('100% %s'))
    expect(r('blåbær syltetøy')).toBe(searchFor('blåbær syltetøy'))
  })

  test('a search template without %s gets the query appended', () => {
    expect(resolveInput('hello world', 'https://s.example/?q=')).toBe('https://s.example/?q=hello%20world')
  })

  test('%s in the middle of the template', () => {
    expect(resolveInput('a b', 'https://s.example/search?q=%s&ia=web')).toBe('https://s.example/search?q=a%20b&ia=web')
  })

  test('unknown schemes are searched, not navigated', () => {
    expect(r('chrome://settings')).toBe(searchFor('chrome://settings'))
    expect(r('foo:bar')).toBe(searchFor('foo:bar'))
    expect(r('mailto:someone@example.com')).toBe(searchFor('mailto:someone@example.com'))
  })
})

describe('resolveInput: never returns a script URL', () => {
  const evil = [
    'javascript:alert(1)',
    'JavaScript:alert(1)',
    ' javascript:alert(1) ',
    'javascript://example.com/%0aalert(1)',
    'javascript:alert(1)//example.com',
    'javascript:alert(1)@example.com',
    'javascript:void(0)',
    'java\tscript:alert(1)',
    'vbscript:msgbox(1)',
    'javascript:alert(document.cookie)',
    'javascript:example.com',
    'x@javascript:alert(1)',
  ]
  for (const input of evil) {
    test(JSON.stringify(input), () => {
      const out = r(input)
      expect(out).toMatch(/^https?:\/\//)
      expect(isNavigable(out)).toBe(true)
      expect(new URL(out).protocol).not.toBe('javascript:')
    })
  }

  test('plain javascript: input becomes a search for the text', () => {
    expect(r('javascript:alert(1)')).toBe(searchFor('javascript:alert(1)'))
  })

  test('a scheme smuggled in as userinfo does not turn into a host visit', () => {
    expect(r('javascript:x@example.com')).toBe(searchFor('javascript:x@example.com'))
  })
})

describe('resolveInput: robustness', () => {
  test('odd input never throws and always yields something loadable', () => {
    const inputs = [
      'user@example.com',
      'user:pass@example.com',
      '@',
      ':',
      '://',
      'http://',
      'https:',
      '[',
      '[::1',
      '%',
      '%E0%A4%A',
      '\u0000',
      'a'.repeat(5000),
      '\ud800',
      'constructor',
      '__proto__',
      'localhost:',
      'localhost:99999999',
      '999.999.999.999',
    ]
    for (const input of inputs) {
      let out = ''
      expect(() => {
        out = r(input)
      }).not.toThrow()
      expect(typeof out).toBe('string')
      expect(out.length).toBeGreaterThan(0)
      expect(out.toLowerCase().startsWith('javascript:')).toBe(false)
    }
  })
})

describe('isNavigable', () => {
  test('allows web, file and internal pages', () => {
    for (const u of ['https://a.b/c', 'http://localhost:3000', 'file:///x', 'about:blank', 'view-source:https://x.y']) {
      expect(isNavigable(u)).toBe(true)
    }
  })

  test('blocks script and unknown schemes, in any spelling', () => {
    for (const u of [
      'javascript:alert(1)',
      'JAVASCRIPT:alert(1)',
      ' javascript:alert(1)',
      '\tjavascript:alert(1)',
      'java\nscript:alert(1)',
      'vbscript:x',
      'chrome://settings',
      'mailto:a@b.c',
      'ftp://a.b',
    ]) {
      expect(isNavigable(u)).toBe(false)
    }
  })

  test('garbage is not navigable and does not throw', () => {
    for (const u of ['', ' ', 'example.com', 'hello world', '://', 'http://']) {
      expect(isNavigable(u)).toBe(false)
    }
  })
})

describe('displayUrl', () => {
  test('strips the scheme and www.', () => {
    expect(displayUrl('https://www.example.com/')).toBe('example.com')
    expect(displayUrl('https://example.com')).toBe('example.com')
    expect(displayUrl('http://www.example.com/a/b')).toBe('example.com/a/b')
  })

  test('keeps path, query, fragment and port', () => {
    expect(displayUrl('https://example.com/a?b=1&c=2#d')).toBe('example.com/a?b=1&c=2#d')
    expect(displayUrl('https://example.com/?q=x')).toBe('example.com/?q=x')
    expect(displayUrl('https://example.com/#top')).toBe('example.com/#top')
    expect(displayUrl('http://localhost:3000/')).toBe('localhost:3000')
    expect(displayUrl('http://localhost:3000/x')).toBe('localhost:3000/x')
  })

  test('only a leading www. label is removed', () => {
    expect(displayUrl('https://wwwx.example.com/')).toBe('wwwx.example.com')
    expect(displayUrl('https://a.www.example.com/')).toBe('a.www.example.com')
    expect(displayUrl('https://example.com/www.')).toBe('example.com/www.')
  })

  test('blank and empty are shown as nothing', () => {
    expect(displayUrl('about:blank')).toBe('')
    expect(displayUrl('')).toBe('')
  })

  test('other schemes and garbage are shown as they are', () => {
    expect(displayUrl('file:///tmp/x.html')).toBe('file:///tmp/x.html')
    expect(displayUrl('view-source:https://x.y')).toBe('view-source:https://x.y')
    expect(displayUrl('not a url')).toBe('not a url')
  })

  test('credentials are not shown', () => {
    expect(displayUrl('https://user:secret@example.com/a')).toBe('example.com/a')
  })
})
