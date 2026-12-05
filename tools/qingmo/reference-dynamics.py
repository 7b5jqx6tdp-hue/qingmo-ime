#!/usr/bin/env python3
"""用固定提交的原始 C++ dynamics.h 生成 Rust 对照夹具；不进入产品构建。"""
from pathlib import Path
import hashlib
import subprocess
import tempfile
import urllib.request

COMMIT = '7bc3fb0005a03aff1c086611e4d52bb7f6444fdd'
URL = f'https://raw.githubusercontent.com/rime/librime/{COMMIT}/src/rime/algo/dynamics.h'
OUTPUT = Path(__file__).resolve().parents[2] / 'crates/qingjian-core/tests/reference/librime'
HEADER_SHA256 = 'bb747303d461a246d907323e601ece2ded6139407920b1127ce016904a47a4bf'

def main():
    header = urllib.request.urlopen(URL, timeout=30).read()
    digest = hashlib.sha256(header).hexdigest()
    if HEADER_SHA256 != 'PENDING' and digest != HEADER_SHA256:
        raise SystemExit('upstream header hash mismatch')
    with tempfile.TemporaryDirectory(prefix='qingmo-rime-reference-') as temp:
        temp = Path(temp)
        (temp / 'dynamics.h').write_bytes(header)
        (temp / 'main.cc').write_text(r'''#include "dynamics.h"
#include <iostream>
#include <iomanip>
int main() {
  std::cout << std::setprecision(17);
  double advances[][4] = {{0,0,0,0},{1,1,0,0},{0,2,1,1},{.1,2,1,1},{0,200,1,0},{0,100000,10,1},{1,1000000000000.,20,999999999999.}};
  for (auto &v : advances) std::cout << "d\t" << v[0] << '\t' << v[1] << '\t' << v[2] << '\t' << v[3] << '\t' << rime::algo::formula_d(v[0],v[1],v[2],v[3]) << '\n';
  double probabilities[][4] = {{0,0,0,0},{0,1,1,1},{0,.5,2,.9950124791926823},{0,.01,200,19.999999},{0,.01,200,20},{0,.01,200,20.000001},{.1,.01,10000,1},{0,.01,100000,0},{0,.8,1000000000000.,300}};
  for (auto &v : probabilities) std::cout << "p\t" << v[0] << '\t' << v[1] << '\t' << v[2] << '\t' << v[3] << '\t' << rime::algo::formula_p(v[0],v[1],v[2],v[3]) << '\n';
}
''')
        subprocess.run(['clang++', '-std=c++17', '-O2', str(temp / 'main.cc'), '-o', str(temp / 'reference')], check=True)
        result = subprocess.check_output([str(temp / 'reference')])
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / 'dynamics.tsv').write_bytes(f'# librime {COMMIT}; dynamics.h sha256={digest}\n# C++ double; tolerance abs=1e-12, rel=1e-12 (fixed before comparison)\n'.encode() + result)
    print(f'{OUTPUT}/dynamics.tsv\nheader sha256={digest}')

if __name__ == '__main__':
    main()
