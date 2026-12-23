%module rust_upcast

// Upcasts to bases which are not at the start of the derived object

%ignore IgnoredBase;

%inline %{
struct First {
  int first;
  First() : first(1) {}
  int get_first() const { return first; }
};

struct Second {
  int second;
  Second() : second(2) {}
  int get_second() const { return second; }
};

struct IgnoredBase {
  int ignored;
  IgnoredBase() : ignored(-1) {}
};

struct Multiple : First, IgnoredBase, Second {
  int multiple;
  Multiple() : multiple(3) {}
};

struct MoreDerived : Multiple {
  virtual ~MoreDerived() {}
};

inline int read_second(const Second &value) {
  return value.second;
}

// Only the derived class has a virtual table pointer
struct NonPolymorphic {
  int plain;
  NonPolymorphic() : plain(4) {}
  int get_plain() const { return plain; }
};

struct Polymorphic : NonPolymorphic {
  virtual ~Polymorphic() {}
  virtual int get_virtual() const { return 5; }
};

// A shared virtual base
struct Top {
  int top;
  Top() : top(6) {}
  virtual ~Top() {}
  int get_top() const { return top; }
};

struct Left : virtual Top {
  int left;
  Left() : left(7) {}
  int get_left() const { return left; }
};

struct Right : virtual Top {
  int right;
  Right() : right(8) {}
  int get_right() const { return right; }
};

struct Bottom : Left, Right {
  int bottom;
  Bottom() : bottom(9) {}
};

template <class T> struct Holder {
  T held;
  Holder() : held(10) {}
  T get_held() const { return held; }
};
%}

%template(HolderInt) Holder<int>;

%inline %{
struct TemplateDerived : First, Holder<int> {
};

// Two bases with the same name in different namespaces
namespace one {
  struct Same {
    int same;
    Same() : same(11) {}
    int get_same() const { return same; }
  };
}

namespace two {
  struct SameDerived : First, one::Same {
  };
}
%}
