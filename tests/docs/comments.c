/* This is an example of an C file with with mistakes in it's comments. */
#include <stdio.h>

// Teh function prints an greeting too the user.
int main(void)
{
    printf("Helo wrold\n"); /* strings are not checked, only coments */
    return 0;
}
