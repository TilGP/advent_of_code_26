import re

lines = []
result = []
sum = 0


file = open('input.txt', 'r')
lines = file.readlines()
file.close()

for index in range(len(lines)):
    match = re.findall('\\d', lines[index])
    print(match)
    result.append('' + match[0] + match[-1])

    print(result[-1])

for num_str in result:
    sum += int(num_str)

print(sum)

