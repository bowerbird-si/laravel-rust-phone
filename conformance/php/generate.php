<?php

declare(strict_types=1);

use Composer\InstalledVersions;
use libphonenumber\NumberParseException;
use Propaganistas\LaravelPhone\PhoneNumber;

require __DIR__.'/vendor/autoload.php';
require __DIR__.'/laravel.php';

$root = dirname(__DIR__);
$packages = [];
foreach (InstalledVersions::getInstalledPackages() as $package) {
    if ($package !== InstalledVersions::getRootPackage()['name']) {
        $packages[$package] = InstalledVersions::getPrettyVersion($package);
    }
}
ksort($packages);

$provenance = [
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $packages,
    'format_version' => 1,
];

$caseIds = [];
foreach (glob($root.'/cases/*.json') ?: [] as $path) {
    $source = json_decode(file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);
    $cases = [];
    foreach ($source['cases'] as $case) {
        $id = $case['id'];
        if (isset($caseIds[$id])) {
            throw new LogicException("Duplicate case ID: {$id}");
        }
        $caseIds[$id] = true;
        try {
            $expected = ['value' => evaluate($case['ability'], $case['input'])];
        } catch (NumberParseException $error) {
            $expected = ['error' => 'parse'];
        } catch (UnexpectedValueException) {
            $expected = ['error' => 'stored_number'];
        } catch (InvalidArgumentException $error) {
            $expected = ['error' => str_starts_with($error->getMessage(), 'Missing country specification')
                ? 'missing_country' : 'invalid_argument'];
        } catch (TypeError $error) {
            if (!str_contains($error->getMessage(), 'getCountryFieldValue()')) {
                throw $error;
            }
            $expected = ['error' => 'country_type'];
        } catch (LogicException $error) {
            if ($error->getMessage() !== 'Cannot use "type" and "notType" simultaneously') {
                throw $error;
            }
            $expected = ['error' => 'configuration'];
        }
        if (($expected['error'] ?? null) !== ($case['error'] ?? null)) {
            throw new LogicException("Unexpected result category in {$id}: ".json_encode($expected));
        }
        $cases[] = [
            'id' => $id,
            'ability' => $case['ability'],
            'input' => $case['input'],
            'expected' => $expected,
        ];
    }
    $fixture = ['generated_by' => $provenance, 'cases' => $cases];
    $json = json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES |
        JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR);
    if (file_put_contents($root.'/fixtures/'.basename($path), $json."\n") === false) {
        throw new RuntimeException("Cannot write fixture for {$path}");
    }
}

/** @param array<string, mixed> $input */
function evaluate(string $ability, array $input): mixed
{
    if (str_starts_with($ability, 'rule.')) {
        return validationCase($ability, $input);
    }
    if (str_starts_with($ability, 'cast.')) {
        return castCase($ability, $input);
    }

    $number = $input['number'] ?? '';
    $countries = $input['countries'] ?? null;
    $phone = (new PhoneNumber($number, $countries))->lenient($input['lenient'] ?? false);
    return match ($ability) {
        'number.construct' => ['raw' => $phone->getRawNumber(), 'country' => $phone->getCountry()],
        'number.country' => $phone->getCountry(),
        'number.is-of-country' => [
            'matches' => $phone->isOfCountry($input['match']),
            'country_after' => $phone->getCountry(),
        ],
        'number.valid-country' => PhoneNumber::isValidCountry($input['country']),
        'number.type' => $phone->getType()->name,
        'number.is-of-type' => $phone->isOfType($input['types']),
        'number.normalize-type' => PhoneNumber::normalizeType($input['type'])->name,
        'number.format' => $phone->format($input['format']),
        'number.format-international' => $phone->formatInternational(),
        'number.format-national' => $phone->formatNational(),
        'number.format-e164' => $phone->formatE164(),
        'number.format-rfc3966' => $phone->formatRFC3966(),
        'number.normalize-format' => PhoneNumber::normalizeFormat($input['format'])->name,
        'number.format-from-country' => $phone->formatForCountry($input['origin']),
        'number.format-mobile-dialing' => $phone->formatForMobileDialingInCountry(
            $input['origin'], $input['with_formatting'] ?? false
        ),
        'number.valid' => $phone->isValid(),
        'number.lenient' => $phone->lenient($input['enable'] ?? true)->isValid(),
        'number.equals' => $phone->equals($input['other'], $input['other_countries'] ?? null),
        'number.not-equals' => $phone->notEquals($input['other'], $input['other_countries'] ?? null),
        'number.raw' => $phone->getRawNumber(),
        'number.libphone-object' => parsedFields($phone),
        'number.to-json' => $phone->toJson(($input['numeric_check'] ?? false) ? JSON_NUMERIC_CHECK : 0),
        'number.json-serialize' => $phone->jsonSerialize(),
        'number.serialize' => $phone->__serialize(),
        'number.unserialize' => unserialize(serialize($phone), ['allowed_classes' => [PhoneNumber::class]])
            ->getRawNumber(),
        'number.display' => (string) $phone,
        'helper.phone' => helper($number, $countries, $input['format'] ?? null),
        default => throw new LogicException("Unknown ability: {$ability}"),
    };
}

/** @return array{calling_code: int, national: string, extension: ?string} */
function parsedFields(PhoneNumber $phone): array
{
    $parsed = $phone->toLibPhoneObject();
    return [
        'calling_code' => $parsed->getCountryCode(),
        'national' => libphonenumber\PhoneNumberUtil::getInstance()->getNationalSignificantNumber($parsed),
        'extension' => $parsed->hasExtension() ? $parsed->getExtension() : null,
    ];
}

function helper(string $number, array|string|null $countries, ?string $format): mixed
{
    $result = phone($number, $countries, $format);
    return $result instanceof PhoneNumber
        ? ['raw' => $result->getRawNumber(), 'country' => $result->getCountry()]
        : $result;
}
