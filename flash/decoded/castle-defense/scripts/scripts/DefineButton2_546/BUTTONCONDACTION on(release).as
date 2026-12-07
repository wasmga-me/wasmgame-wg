on(release){
   if(spendable >= 750)
   {
      spendable -= 750;
      armortotal += 100;
      armor += 100;
      armorbar.gotoAndStop(101 - int(armor / armortotal * 100));
      SFXfortify.gotoAndPlay(2);
   }
}
