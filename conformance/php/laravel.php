<?php

declare(strict_types=1);

use Illuminate\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Translation\ArrayLoader;
use Illuminate\Translation\Translator;
use Illuminate\Validation\Factory;
use Propaganistas\LaravelPhone\Casts\E164PhoneNumberCast;
use Propaganistas\LaravelPhone\Casts\RawPhoneNumberCast;
use Propaganistas\LaravelPhone\PhoneNumber;
use Propaganistas\LaravelPhone\PhoneServiceProvider;
use Propaganistas\LaravelPhone\Rules\Phone;

/** @param array<string, mixed> $input */
function validationCase(string $ability, array $input): bool|string
{
    $translator = new Translator(new ArrayLoader, 'nl');
    $translator->addLines(['validation.phone' => $input['message'] ?? 'Ongeldig telefoonnummer voor :attribute.'], 'nl');
    $container = new Container;
    $factory = new Factory($translator, $container);
    $container->instance('validator', $factory);
    (new PhoneServiceProvider($container))->register();

    Phone::setDefaultCountry($input['defaults'] ?? []);
    if (isset($input['parameters']) || $ability === 'rule.alias') {
        $parameters = implode(',', $input['parameters'] ?? []);
        $rule = $parameters === '' ? 'phone' : "phone:{$parameters}";
    } else {
        $rule = $ability === 'rule.factory' ? Illuminate\Validation\Rule::phone() : new Phone;
        $options = $input['options'] ?? [];
        $rule->country($options['countries'] ?? [])
            ->type($options['allow_types'] ?? [])
            ->notType($options['block_types'] ?? []);
        if (isset($options['country_field'])) {
            $rule->countryField($options['country_field']);
        }
        foreach (['lenient', 'international', 'mobile', 'fixed_line'] as $name) {
            if ($options[$name] ?? false) {
                $rule->$name();
            }
        }
    }

    $field = $input['field'] ?? 'phone';
    $rules = [];
    if ($input['nullable'] ?? false) {
        $rules[] = 'nullable';
    }
    if (isset($input['required_if'])) {
        $rules[] = 'required_if:'.implode(',', $input['required_if']);
    }
    $rules[] = $rule;
    $validator = $factory->make($input['data'], [$field => $rules]);
    $valid = $validator->passes();
    return $ability === 'rule.translation' ? $validator->errors()->first($field) : $valid;
}

/** @param array<string, mixed> $input */
function castCase(string $ability, array $input): mixed
{
    $field = $input['field'] ?? 'phone';
    $attributes = $input['attributes'] ?? [];
    $parameters = $input['parameters'] ?? [];
    $value = $input['value'] ?? null;

    if ($ability === 'cast.country-hints') {
        $cast = new class (...$parameters) extends RawPhoneNumberCast {
            public function hints(string $key, array $attributes): array
            {
                return array_values($this->getPossibleCountries($key, $attributes));
            }
        };
        return $cast->hints($field, $attributes);
    }

    $model = new class extends Model {};
    $class = str_starts_with($ability, 'cast.e164.') ? E164PhoneNumberCast::class : RawPhoneNumberCast::class;
    $model->mergeCasts([$field => $class.($parameters ? ':'.implode(',', $parameters) : '')]);
    if (str_ends_with($ability, '.set')) {
        $model->setRawAttributes($attributes);
        if ($input['from_phone'] ?? false) {
            $value = new PhoneNumber($value, $input['countries'] ?? null);
        }
        $model->setAttribute($field, $value);
        return $model->getAttributes()[$field] ?? null;
    }

    Arr::set($attributes, $field, $value);
    $model->setRawAttributes($attributes);
    if (str_ends_with($ability, '.serialize')) {
        return $model->attributesToArray()[$field] ?? null;
    }
    $phone = $model->getAttribute($field);
    return $phone === null ? null : [
        'raw' => $phone->getRawNumber(),
        'country' => $phone->getCountry(),
        'e164' => $phone->formatE164(),
    ];
}
