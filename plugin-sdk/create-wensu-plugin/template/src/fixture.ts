export interface FixtureCard {
  title: string
  body: string
  tag: string
}

export const fixtureCards: FixtureCard[] = [
  {
    title: 'No host needed',
    body: 'This card comes from a local fixture. The panel renders before any capability call.',
    tag: 'fixture',
  },
  {
    title: 'Theme follows Wensu',
    body: 'applyThemeTokens copies the host CSS variables onto <html>; the fallbacks keep vite dev usable.',
    tag: 'theme',
  },
  {
    title: 'Add capabilities deliberately',
    body: 'Declare a capability in plugin.json and permissions together; the host rejects unknown or unauthorized pairs.',
    tag: 'manifest',
  },
]
