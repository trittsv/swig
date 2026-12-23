%module rust_numinputs

// Parameters without an input in the target language

%typemap(in, numinputs=0) int *IGNORED (int temp) "temp = 7; $1 = &temp;"
%typemap(in, numinputs=0) int HIDDEN "$1 = 5;"

%typemap(ctype) (int COUNT, int VALUE) "int"
%typemap(imtype) (int COUNT, int VALUE) "c_int"
%typemap(rusttype) (int COUNT, int VALUE) "c_int"
%typemap(rustin) (int COUNT, int VALUE) "$rustinput"
%typemap(in) (int COUNT, int VALUE) "$1 = 10; $2 = $input;"

%inline %{
int ignored_function(int a, int *IGNORED, int b) {
  return a * 100 + *IGNORED * 10 + b;
}

struct Ignoring {
  int value;
  Ignoring(int *IGNORED, int a) : value(*IGNORED + a) {}
  int method(int a, int *IGNORED, int b) const { return a * 100 + *IGNORED * 10 + b; }
  int only(int *IGNORED) const { return *IGNORED; }
  int two(int *IGNORED, int HIDDEN) const { return *IGNORED * 10 + HIDDEN; }
  int pair(int COUNT, int VALUE, int a) const { return COUNT * VALUE + a; }
  static int static_method(int HIDDEN, int a) { return HIDDEN * 10 + a; }
};
%}
