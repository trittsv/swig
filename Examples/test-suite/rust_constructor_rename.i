%module rust_constructor_rename

%rename(from_int) Renamed::Renamed(int);
%rename(from_text) Renamed::Renamed(const char *);
%rename(from_text) Renamed::Renamed(const char *, int);

%inline %{
struct Renamed {
  int value;
  Renamed() : value(1) {}
  Renamed(int v) : value(v) {}
  Renamed(const char *) : value(3) {}
  Renamed(const char *, int v) : value(v) {}
};

template <class T> struct Wrapped {
  T value;
  Wrapped(T v) : value(v) {}
};
%}

%template(WrappedInt) Wrapped<int>;
