<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** Load the C library once. Order: RICEMATH_MIE_LIB, then the `lib/` folder of the package, then the system search. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Give the object that calls the C library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Give the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_mie_capi.dll',
            'Darwin' => 'libricemath_mie_capi.dylib',
            default => 'libricemath_mie_capi.so',
        };
    }

    /**
     * Give the places to try, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $found = [];
        $env = getenv('RICEMATH_MIE_LIB');
        if (is_string($env) && $env !== '') {
            $found[] = $env;
        }
        $found[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $found[] = self::fileName();
        return $found;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new MieException(ErrorKind::LoadFailed, reason: 'the PHP extension ffi is not loaded');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $place) {
            if (str_contains($place, '/') && !is_file($place)) {
                $tried[] = "{$place} (no such file)";
                continue;
            }
            try {
                return \FFI::cdef($declarations, $place);
            } catch (\FFI\Exception $error) {
                $tried[] = "{$place} ({$error->getMessage()})";
            }
        }
        $reason = 'the C library was not loaded; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_MIE_LIB to the full path of ' . self::fileName()
            . ' and set ffi.enable to 1 (or preload).';
        throw new MieException(ErrorKind::LoadFailed, field: 'RICEMATH_MIE_LIB', reason: $reason);
    }
}
