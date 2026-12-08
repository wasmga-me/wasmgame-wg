on(release){
   if(spendable >= 25000)
   {
      spendable -= 25000;
      workshop = 1;
      workshop_._visible = 0;
      workshop__._visible = 1;
      SFXpurchase.gotoAndPlay(2);
   }
}
