import sys
from tempfile import TemporaryDirectory
from pathlib import Path

sys.path.insert(0, str(Path("scripts").resolve()))
from sync import engine, exchange, Remote


class Store:
    data = None
    tag = None
    def request(self, method, data=None, condition=None):
        if method == "GET":
            return self.tag, self.data
        assert condition == ({"If-Match": self.tag} if self.tag else {"If-None-Match": "*"})
        assert b"synthetic" not in data
        self.tag = '"revision"'
        self.data = data


with TemporaryDirectory() as a, TemporaryDirectory() as b:
    store = Store()
    a, b = Path(a), Path(b)
    lib = Path("target/release/libdisargency.so")
    x, y = [engine(lib, p, f"local-password-{i}", "shared synthetic secret") for i,p in enumerate((a,b))]
    for i, client in enumerate((x,y)):
        client("save", note={"reviewed":True, "concern":f"synthetic-{i}"})
    assert exchange(a,x,store) == 0
    assert exchange(b,y,store) == 1
    assert exchange(a,x,store) == 1
    assert exchange(b,y,store) == 0
    assert len(x("list")) == len(y("list")) == 2
    store.data = store.data[:-1]
    try:
        exchange(a,x,store)
        raise AssertionError("Truncation accepted")
    except ValueError:
        assert not (a/"handoff.bundle").exists()
    try:
        Remote("http://example.org", "test")
        raise AssertionError("Plain HTTP accepted")
    except ValueError:
        print("Two notebooks converged. Corruption and HTTP rejected.")
