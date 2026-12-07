if(cscore > 2000)
{
   cscore -= 1000;
   cspendable += 1000;
   ctotalscore += 1000;
}
if(cscore > 0)
{
   cscore -= 29;
   cspendable += 29;
   ctotalscore += 29;
   if(cscore < 0)
   {
      cspendable += cscore;
      ctotalscore += cscore;
      cscore = 0;
   }
}
else
{
   if(ckillbonus > 2000)
   {
      ckillbonus -= 1000;
      cspendable += 1000;
      ctotalscore += 1000;
   }
   if(ckillbonus > 0)
   {
      ckillbonus -= 29;
      cspendable += 29;
      ctotalscore += 29;
      if(ckillbonus < 0)
      {
         cspendable += ckillbonus;
         ctotalscore += ckillbonus;
         ckillbonus = 0;
      }
   }
   else
   {
      if(upkeep < -2000)
      {
         upkeep += 1000;
         cspendable -= 1000;
      }
      if(upkeep < 0)
      {
         upkeep += 29;
         cspendable -= 29;
         if(upkeep > 0)
         {
            cspendable -= upkeep;
            upkeep = 0;
         }
      }
   }
}
if(cscore == 0 && ckillbonus == 0 && upkeep == 0)
{
   _root.spendable = cspendable;
   _root.totalscore += _root.score + _root.killbonus;
   _root.score = 0;
   _root.killbonus = 0;
   _root.gotoAndStop(28);
}
else
{
   gotoAndPlay(20);
}
