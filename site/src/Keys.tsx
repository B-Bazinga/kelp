import { Fragment } from 'react';

/** A shortcut, such as Alt+Shift+K, with a plus between the keys. */
export const Keys = ({ k }: { k: string }) => <span className="combo">{k.split('+').map((x, i) => <Fragment key={x}>{i > 0 && <i>+</i>}<kbd>{x}</kbd></Fragment>)}</span>;
