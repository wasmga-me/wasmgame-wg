on(release){
   if(spendable >= 40000)
   {
      spendable -= 40000;
      manapool = 1;
      manapool_._visible = 0;
      manapool__._visible = 1;
      SFXpurchase.gotoAndPlay(2);
   }
}
