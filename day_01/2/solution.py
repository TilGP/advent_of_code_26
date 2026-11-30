import re

lines = []
result = []
sum = 0

map = {
    'one': '1',
    'two': '2',
    'three': '3',
    'four': '4',
    'five': '5',
    'six': '6',
    'seven': '7',
    'eight': '8',
    'nine': '9',
}

#file = open('example.txt', 'r')
file = open('input.txt', 'r')
lines = file.readlines()
file.close()

for index in range(len(lines)):
    matches = re.findall('(?=(\\d|one|two|three|four|five|six|seven|eight|nine))', lines[index])
    print(matches)
    for j in range(len(matches)):
        if matches[j] in map:
            matches[j] = map[matches[j]]
    print(matches)
    result.append('' + matches[0] + matches[-1])

    print(int(result[-1]))

for num_str in result:
    sum += int(num_str)

print(sum)

