# Recursive is one family that runs from plain to relaxed and from proportional to mono. Three cuts of it, so the page stays small.
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont as cut
src="node_modules/@fontsource-variable/recursive/files/recursive-latin-full-normal.woff2"
for name,axes in {"rec-sans":dict(MONO=0,CASL=.45,slnt=0,CRSV=0),"rec-italic":dict(MONO=0,CASL=.45,slnt=-13,CRSV=1),"rec-mono":dict(MONO=1,CASL=0,slnt=0,CRSV=0)}.items():
    f=cut(TTFont(src),{**axes,"wght":(300,400,800)}); f.flavor="woff2"; f.save(f"made/{name}.woff2")
