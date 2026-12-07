var cscore = _root.score;
var ckillbonus = _root.killbonus;
var cspendable = _root.spendable;
var ctotalscore = _root.totalscore;
var upkeep;
var upkeep = - (_root.archers * 200 + _root.wizards * 200 + _root.craftsmen * 50);
while(- upkeep > cspendable)
{
   if(_root.archers >= _root.craftsmen && _root.archers >= _root.wizards)
   {
      _root.archers--;
      _root.sacarchers++;
   }
   else if(_root.craftsmen >= _root.wizards && _root.craftsmen >= _root.archers)
   {
      _root.craftsmen--;
      _root.saccraftsmen++;
   }
   else if(_root.wizards >= _root.archers && _root.wizards >= _root.craftsmen)
   {
      _root.wizards--;
      _root.sacwizards++;
   }
   upkeep = - (_root.archers * 200 + _root.wizards * 200 + _root.craftsmen * 200);
}
