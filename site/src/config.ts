/** The one place to change addresses. The star count shows up by itself once this repository is public. */
export const REPO = 'B-Bazinga/kelp';
export const GITHUB = `https://github.com/${REPO}`;
export const SETUP = 'KelpSetup.exe';
/** The way from one page of the guide to another. The first one lives at docs/ itself, the others one folder deeper. */
export const way = (from: string, to: string) => (from === 'start' ? (to === 'start' ? './' : `./${to}/`) : to === 'start' ? '../' : `../${to}/`);
