class ScoreKeeper
{
   var landerClip;
   var landingSpots;
   var myLander;
   var nbrHardLandings;
   var nbrSoftLandings;
   var score;
   var spotScore_arr;
   var theView;
   function ScoreKeeper(theView, myLander)
   {
      this.theView = theView;
      this.myLander = myLander;
      this.landingSpots = theView.landingSpots_mc;
      this.landerClip = theView.landerHolder_mc.lander_mc.landerBody_mc;
      this.spotScore_arr = new Array(0,30,10,10,5,10,10,5,10,10,5,10,5,10,50,30);
      this.initialize();
   }
   function initialize()
   {
      this.score = 0;
      this.nbrSoftLandings = 0;
      this.nbrHardLandings = 0;
      for(var _loc2_ in this.landingSpots)
      {
         this.landingSpots[_loc2_].landedOn = false;
         this.landingSpots[_loc2_]._visible = false;
      }
   }
   function updateLandings()
   {
      var _loc2_;
      for(var _loc3_ in this.landingSpots)
      {
         if(this.landerClip.hitTest(this.landingSpots[_loc3_]))
         {
            if(this.landingSpots[_loc3_].landedOn == false)
            {
               this.landingSpots[_loc3_].landedOn = true;
               _loc2_ = Number(this.landingSpots[_loc3_]._name.slice(4));
               if(this.myLander.crashState != "crashLanded")
               {
                  this.score += this.spotScore_arr[_loc2_];
                  if(this.myLander.crashState == "softLanded")
                  {
                     this.nbrSoftLandings += 1;
                     this.score += 10;
                  }
                  else if(this.myLander.crashState == "hardLanded")
                  {
                     this.nbrHardLandings += 1;
                  }
               }
            }
         }
      }
   }
}
