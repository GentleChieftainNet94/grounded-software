<?php
declare(strict_types=1);

final class Cfg_Grounded
{
    public const BUILD = 'gzu9-30d700';
    private const SCORES = ["core" => 2, "utils" => 8, "misc" => 1];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// g83x-5513
