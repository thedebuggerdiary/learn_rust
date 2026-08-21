#include <iostream>

int* dangling_pointer() {
    int local = 42;
    return &local;  // returns the address of a variable that is about to go out of scope
}

int main() {
    int* p = dangling_pointer();
    std::cout << "Value: " << *p << std::endl;  // undefined behavior: reads freed stack memory
    return 0;
}
