/** The one place to change addresses. */
export const REPO = 'B-Bazinga/kelp';
export const GITHUB = `https://github.com/${REPO}`;
/** Always the installer of the newest release. GitHub sends it as a file, so a click starts the download. */
export const SETUP = `${GITHUB}/releases/latest/download/KelpSetup.exe`;
export const SOCIAL: [string, string, string][] = [['GitHub', GITHUB, 'simple-icons_github'], ['X', 'https://x.com/NeveChrono', 'x-logo-bold'], ['LinkedIn', 'https://www.linkedin.com/in/r4rover/', 'linkedin-logo-fill']];
/** The way from one page of the guide to another. The first one lives at docs/ itself, the others one folder deeper. */
export const way = (from: string, to: string) => (from === 'start' ? (to === 'start' ? './' : `./${to}/`) : to === 'start' ? '../' : `../${to}/`);
