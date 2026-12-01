I will fix only the listed clang-tidy and cppcheck findings in the two allowed C files.
I will preserve test checks, call order, outputs, and run the C lint gate step if tools exist.
Clang-tidy first found remaining macro bound arguments and grouped declarations; split and parenthesized them.
clang-tidy and cppcheck now pass across all C files. Running the full project gate next.
