onClipEvent(load){
   _parent.v.speedDown += _parent.v.speedDown * 0.01;
   _parent.v.intervalFall -= _parent.v.intervalFall * 0.04;
   if(_parent.v.intervalFall < 700)
   {
      _parent.v.intervalFall = 700;
   }
   _parent.v.distBetweenFallObj -= _parent.v.distBetweenFallObj * 0.01;
   _parent.v.PlateSpeed += _parent.v.PlateSpeed * 0.01;
   trace(_parent.v.speedDown + " : " + _parent.v.intervalFall + " : " + _parent.v.distBetweenFallObj + " : " + _parent.v.PlateSpeed);
   _parent.v.nbrSandwich = 0;
   _parent.v.levelNumber++;
   switch(_parent.v.levelNumber)
   {
      case _parent.v.ecranCumul[0]:
         _parent.comment = "Nombre de sandwich";
         _parent.cumulatif = _parent.v.sandwichCumul;
         break;
      case _parent.v.ecranCumul[1]:
         _parent.comment = "Nombre de sandwich";
         _parent.cumulatif = _parent.v.sandwichCumul;
         break;
      case _parent.v.ecranCumul[2]:
         _parent.comment = "Nombre de sandwich";
         _parent.cumulatif = _parent.v.sandwichCumul;
         break;
      default:
         _parent.comment = "";
         _parent.cumulatif = "";
   }
   _parent.v.sandwichHeight = 1;
   _parent.v.fallNumber = 100;
   var startRanBread = 9;
   _parent.v.RandomBread = random(4) + startRanBread;
}
