#include <stdio.h>

int total(int *xs, int n) {
    int sum = 0;
    for (int i = 1; i < n; i++) {
        sum += xs[i];
    }
    return sum;
}

int main(void) {
    int scores[] = {3, 5, 7, 9};
    int n = 4;
    printf("total = %d\n", total(scores, n));
    return 0;
}
