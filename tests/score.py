"""Compare decoded words using the same normalization for all systems."""
import re
import unicodedata


def words(text):
    text = unicodedata.normalize("NFKC", text).casefold()
    text = text.translate(str.maketrans("يك", "یک", "ـ'’"))
    return "".join(" " if unicodedata.category(c).startswith("P") else c
                   for c in text if unicodedata.category(c) not in ("Mn", "Cf")).split()


def distance(a, b):
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        prev, row = row, [i]
        for j, y in enumerate(b, 1):
            row.append(min(row[-1]+1, prev[j]+1, prev[j-1]+(x != y)))
    return row[-1]


def score(reference, output):
    ref = words(reference)
    hyp = words(re.sub(r"^\[[^\n\]]*\]\s*", "", output, flags=re.M))
    return distance(ref, hyp), len(ref)


if __name__ == "__main__":
    assert score("جِن میں", "[0.2s • ur manual] جن میں") == (0, 2)
    assert score("ماءٌ، كثير", "ماء كثير") == (0, 2)
    assert score("Don't go", "Go") == (1, 2)
    assert score("a b", "b a c") == (2, 2)
    assert score("No change", "") == (2, 2)
