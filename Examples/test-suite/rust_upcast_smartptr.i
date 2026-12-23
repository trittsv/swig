%module rust_upcast_smartptr

// Upcasts with %shared_ptr classes, to bases which are not at the start of the derived object

%warnfilter(SWIGWARN_LANG_SMARTPTR_MISSING);

// The destructor of a '%shared_ptr' base cannot be used for a class which is not one
%nodefaultdtor PlainDerived;

%{
#include <boost/shared_ptr.hpp>
%}

%include <boost_shared_ptr.i>

%shared_ptr(SharedSecond)
%shared_ptr(SharedTop)
%shared_ptr(SharedDerived)
%shared_ptr(SharedVirtual)
%shared_ptr(SharedPlainBase)
%shared_ptr(SharedHolder<int>)

%inline %{
static int shared_alive = 0;

struct SharedFirst {
  int first;
  SharedFirst() : first(1) {}
  int get_first() const { return first; }
};

struct SharedSecond {
  int second;
  SharedSecond() : second(2) { ++shared_alive; }
  SharedSecond(const SharedSecond &other) : second(other.second) { ++shared_alive; }
  ~SharedSecond() { --shared_alive; }
  int get_second() const { return second; }
};

struct SharedTop {
  int top;
  SharedTop() : top(3) {}
  int get_top() const { return top; }
};

template <class T> struct SharedHolder {
  T held;
  SharedHolder() : held(4) {}
  T get_held() const { return held; }
};

int shared_alive_count() { return shared_alive; }
%}

%template(SharedHolderInt) SharedHolder<int>;

%inline %{
struct SharedDerived : SharedHolder<int>, SharedSecond {
};

struct SharedVirtual : SharedSecond, virtual SharedTop {
  virtual ~SharedVirtual() {}
};

// The base is not a smart pointer class
struct SharedPlainBase : SharedSecond, SharedFirst {
};

// Only the base is a smart pointer class
struct PlainDerived : SharedFirst, SharedSecond {
};

int shared_read(boost::shared_ptr<SharedSecond> second) { return second->second; }
%}

// There is no upcast to define this name already
%extend PlainDerived {
  int as_SharedSecond() const { return $self->second; }
}
