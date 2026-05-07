#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <ctype.h>

int main(int argc, char * argv[]) {
	if (argc == 2) {
		FILE* fptr;
		
		uint8_t line[16];
		
		fptr = fopen(argv[1], "rb");
		
		if(!fptr) {
			perror("Error");
			return 0;
		}
		
		size_t f;
		int offset = 0;
		printf("%d | ", offset);
		while ((f = fread(line, 1,sizeof(line), fptr)) > 0) {
			for (size_t i = 0; i < 16; i++) {
				printf(" %02X", line[i]);
			}
			
			printf(" | ");
			for (size_t i = 0; i < f; ++i) {
				putchar(isprint(line[i]) ? line[i] : '.');
			}
			printf("\n");
			offset += 10;
			printf("%d | ", offset);
		}
		putchar('\n');
		return 0;
		
	} else {
		printf("Usage: hexread file\n");
		return 0;
	}
	return 0;
}
