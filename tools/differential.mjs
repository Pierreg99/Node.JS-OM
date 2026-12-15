// Development-only reference check. No Node dependency in the runtime.
import {spawnSync} from 'node:child_process';
import {mkdtempSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import assert from 'node:assert/strict';
const fixtures = [
  'console.log(2+3*4);',
  'let Grüße=42;console.log(Grüße);',
  'console.log(1/0);console.log(0/0);console.log(0);',
  String.raw`console.log("\uD800");`,
  String.raw`console.log("\u{1F680}");`,
  String.raw`let a="\uD83D";console.log(a+"\uDE80");`,
  String.raw`console.log("\x41\0\b\f\v");`,
  String.raw`console.log("\u{000000000041}");`,
  String.raw`console.log("\z");`,
  "console.log('a\\\r\nb');",
  "console.log('\u2028');",
  "console.log(/*comment*/ .5+2e1);",
];
const dir=mkdtempSync(join(tmpdir(),'omjs-diff-'));
try {
  const script=join(dir,'fixture.js');
  const binary=resolve(process.argv[2] ?? 'target/release/omjs');
  for (const [i,source] of fixtures.entries()) {
    writeFileSync(script,source);
    const ref=spawnSync(process.execPath,[script],{timeout:5000,maxBuffer:65536});
    const actual=spawnSync(binary,[script],{timeout:5000,maxBuffer:65536});
    assert.equal(ref.status,0,'reference '+i+': '+ref.stderr);
    assert.equal(actual.status,0,'OM.JS '+i+': '+(actual.error ?? actual.stderr));
    assert.deepEqual(actual.stdout,ref.stdout,'stdout fixture '+i);
  }
  // Explicit known host-console difference, not silently counted as parity.
  writeFileSync(script,'console.log(-0);');
  const negativeZeroRef=spawnSync(process.execPath,[script],{timeout:5000,maxBuffer:65536});
  const negativeZeroActual=spawnSync(binary,[script],{timeout:5000,maxBuffer:65536});
  assert.equal(negativeZeroRef.status,0);
  assert.equal(negativeZeroActual.status,0);
  assert.equal(negativeZeroRef.stdout.toString(),'-0\n');
  assert.equal(negativeZeroActual.stdout.toString(),'0\n');
  console.log('Known divergence: negative zero console formatting (Node -0, OM.JS 0)');
  console.log('Differential fixtures passed: '+fixtures.length+'; reference '+process.version);
} finally { rmSync(dir,{recursive:true,force:true}); }
