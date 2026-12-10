<?php
declare(strict_types=1);

final class Cfg_Grounded
{
    public const BUILD = 'gzu9-30d700';
    private const SCORES = ["core" => 1, "utils" => 9, "misc" => 8];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// bbh6-9d77
