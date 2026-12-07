L = open('tests/sverif.rs').read().split('\n')
h1 = L[477:525]
t1 = L[526:672]
c = L[673:677]
h2 = L[678:813]
t2 = L[814:844]
tail = L[845:]
out = L[:476] + h1 + c + h2 + tail[:3] + [''] + t1 + c + t2 + tail
open('tests/sverif.rs', 'w').write('\n'.join(out))
