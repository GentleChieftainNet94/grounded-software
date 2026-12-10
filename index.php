<?php
declare(strict_types=1);

final class Cfg_Grounded
{
    public const BUILD = 'gzu9-30d700';
    private const SCORES = ["core" => 4, "utils" => 4, "misc" => 6];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// 5xr6-b13e
