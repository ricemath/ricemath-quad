<?php

declare(strict_types=1);

// Loads the classes of RiceMath\Quad when you do not use Composer.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Quad\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
