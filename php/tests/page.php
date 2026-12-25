<?php

declare(strict_types=1);

// php/README.md: structure, one line for each function, and each example runs with the output of the page.
require __DIR__ . '/bootstrap.php';

use RiceMath\Quad\Quad;

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(str_contains($page, '<!-- user-page -->') && str_contains($page, '## Release notes'), 'page structure');
check(!preg_match('/Maven Central|Packagist|NuGet|Swift package/i', $page), 'no claim of a package index');
// The Languages line names other languages that are under construction; PHP is not one of them.
$body = preg_replace('/^\*\*Languages:\*\*.*$/m', '', $page);
check(!preg_match('/under construction/i', $body), 'the page is not under construction');
check(!str_contains($page, 'PHP (under construction)'), 'PHP is not under construction in the Languages line');
check(str_contains($page, 'github.com/ricemath/ricemath-quad/tree/main/php'), 'link to the source folder');

foreach (array_unique(array_map(static fn (string $c): string => splitName($c)[0], headerFunctions())) as $base) {
    check(str_contains($page, '`' . camel($base) . '`'), "undocumented: $base");
}
foreach ((new ReflectionClass(Quad::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
    check(str_contains($page, '`' . $method->getName() . '`'), 'undocumented method ' . $method->getName());
}

preg_match_all('/```php\n(.*?)```/s', $page, $programs);
preg_match_all('/Output:\n\n```text\n(.*?)```/s', $page, $outputs);
check(count($programs[1]) > 0 && count($programs[1]) === count($outputs[1]), 'each program has one output block');
$folder = repoRoot() . '/target/php/page';
if (!is_dir($folder)) {
    mkdir($folder, 0777, true);
}
$require = "require __DIR__ . '/vendor/autoload.php';";
foreach ($programs[1] as $i => $program) {
    check(str_contains($program, $require), 'a program loads the Composer autoloader');
    // The Composer path repository gives vendor/autoload.php; here the source folder is used instead.
    $file = "$folder/example$i.php";
    file_put_contents($file, str_replace($require, "require '" . repoRoot() . "/php/src/autoload.php';", $program));
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($file) . ' 2>&1';
    $output = (string) shell_exec($command);
    check(trim($output) === trim($outputs[1][$i]), "output of program $i differs from the page: $output");
}
fwrite(STDOUT, 'PHP page OK: every function, and ' . count($programs[1]) . " programs give the output of the page\n");
