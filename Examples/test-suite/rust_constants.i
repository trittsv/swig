%module rust_constants

%ignore Skipped;
%catches(int) throw_int;
%catches(const char *) throw_text;
%catches(Thrown) throw_object;

%inline %{
#define PLAIN_STRING "plain"
#define QUOTED_STRING "a \"quoted\"\\\n"
#define OCTAL 010
#define UNSIGNED_LITERAL 4000000000U
#define FLOAT_LITERAL 1.5F
#define LEADING_POINT .25
#define LETTER 'x'
#define SHIFTED (1 << 4)
#define LESS (1 < 2)

enum Flags {
  None,
  First = 1 << 0,
  Second = 1 << 1,
  Both = First | Second,
  Third = Both + 1,
  Next,
  Alias = Second,
  Inverted = ~First,
  Letter = 'x',
  Skipped = 200,
  AfterSkipped
};

enum { UnnamedFirst, UnnamedSecond, UnnamedShifted = 1 << 5, UnnamedLast };

enum Empty {};

int flag_value(Flags flag) { return flag; }
Flags second_flag() { return Alias; }

struct Limits {
  static const unsigned int LIMIT = 7u;
};

struct Thrown {};
void throw_int() { throw 7; }
void throw_text() { throw "text"; }
void throw_object() { throw Thrown(); }
%}
