on(press){
   if(spendable >= 500)
   {
      spendable -= 500;
      armor += 250;
      if(armor > armortotal)
      {
         armor = armortotal;
      }
      armorbar.gotoAndStop(101 - int(armor / armortotal * 100));
      SFXrepair2.gotoAndPlay(2);
   }
}
