function stickA()
{
   this.num = numA;
   this.mode = -1;
   numA++;
}
function addConverts(num)
{
   converts += num;
   var i = 1;
   while(i < 12)
   {
      eval("convert" + i)._visible = 0;
      i++;
   }
   var i = 1;
   while(i <= converts)
   {
      eval("convert" + i)._visible = 1;
      i++;
   }
}
function deployKamikazee()
{
   var i = 0;
   while(i < 5)
   {
      if(kamikazees[i] == 0)
      {
         kamikazees[i] = 1;
         addConverts(-1);
         with(eval("kamikazee" + i))
         {
            gotoAndStop(1);
            _x = 270;
            _y = 300;
         }
         i = 5;
      }
      i++;
   }
}
function moveKamikazee(num)
{
   with(eval("kamikazee" + num))
   {
      _x -= 2;
      if(_x < -30)
      {
         kamikazees[num] = 0;
      }
   }
}
function explodeKamikazee(x)
{
   if(_root.sound == 1)
   {
      SFXbomb.gotoAndPlay(2);
   }
   var i = 0;
   while(i < Math.min(int(ticks / stickrate) + 1,stickmax))
   {
      with(eval("stickA" + i))
      {
         xdif = Math.abs(_x - x);
         if(xdif < 100 && sticksA[i].mode > -1 && sticksA[i].mode < 3)
         {
            if(_root.sound == 1)
            {
               eval("_parent.SFXsplatter" + random(3)).gotoAndPlay(2);
            }
            sticksA[i].mode = 12;
         }
      }
      i++;
   }
   var i = 0;
   while(i < 5)
   {
      if(x == eval("kamikazee" + i)._x)
      {
         kamikazees[i] = 0;
         i = 5;
      }
      i++;
   }
}
function explodeEnemy(x)
{
   if(_root.sound == 1)
   {
      SFXbomb.gotoAndPlay(2);
   }
   var i = 0;
   while(i < Math.min(int(ticks / stickrate) + 1,stickmax))
   {
      with(eval("stickA" + i))
      {
         xdif = Math.abs(_x - x);
         if(xdif < 100 && sticksA[i].mode > -1 && sticksA[i].mode < 3)
         {
            if(_root.sound == 1)
            {
               eval("_parent.SFXsplatter" + random(3)).gotoAndPlay(2);
            }
            sticksA[i].mode = 12;
         }
      }
      i++;
   }
   var i = 20;
   while(i < 25)
   {
      if(x == eval("stickA" + i)._x)
      {
         sticksA[i].mode = 9;
         i = 25;
      }
      i++;
   }
}
function castSpell1(num)
{
   if(_root.sound == 1)
   {
      SFXspell.gotoAndPlay(2);
   }
   eval("SFXsplatter" + random(3)).gotoAndPlay(2);
   sticksA[num].mode = 12;
   mana -= 300;
   spellmode = 0;
   spell1._xscale = 100;
   spell1._yscale = 100;
   Mouse.show();
   skullCursor.stopDrag();
   skullCursor._x = -50;
}
function castSpell2(num)
{
   if(_root.sound == 1)
   {
      SFXspell3.gotoAndPlay(2);
   }
   sticksA[num].mode = 12;
   explodeKamikazee(eval("stickA" + num)._x);
   rnd = random(1000);
   _root.attachMovie("explosion","explosion" + rnd,100000 + rnd);
   with(eval("explosion" + rnd))
   {
      _x = eval("stickA" + num)._x;
      _y = eval("stickA" + num)._y;
   }
   mana -= 800;
   spellmode = 0;
   spell2._xscale = 100;
   spell2._yscale = 100;
   Mouse.show();
   explodeCursor.stopDrag();
   explodeCursor._x = -50;
}
function castSpell3(num)
{
   if(_root.sound == 1)
   {
      SFXconvert.gotoAndPlay(2);
   }
   sticksA[num].mode = 12;
   rnd = random(1000);
   _root.attachMovie("convertBeam","convertBeam" + rnd,100000 + rnd);
   with(eval("convertBeam" + rnd))
   {
      _x = eval("stickA" + num)._x;
      _y = eval("stickA" + num)._y + 15;
   }
   with(eval("stickA" + num))
   {
      _x = -100;
   }
   addConverts(1);
   mana -= 2000;
   spellmode = 0;
   spell3._xscale = 100;
   spell3._yscale = 100;
   Mouse.show();
   convertCursor.stopDrag();
   convertCursor._x = -50;
}
function selectSpell1()
{
   if(gamemode == 1)
   {
      if(mana >= 300 && spellmode == 0)
      {
         spell1._xscale = 150;
         spell1._yscale = 150;
         spellmode = 1;
         Mouse.hide();
         startDrag("skullCursor",1);
      }
   }
}
function selectSpell2()
{
   if(gamemode == 1)
   {
      if(mana >= 800 && spellmode == 0)
      {
         spell2._xscale = 150;
         spell2._yscale = 150;
         spellmode = 2;
         Mouse.hide();
         startDrag("explodeCursor",1);
      }
   }
}
function selectSpell3()
{
   if(gamemode == 1)
   {
      if(mana >= 2000 && spellmode == 0)
      {
         spell3._xscale = 150;
         spell3._yscale = 150;
         spellmode = 3;
         Mouse.hide();
         startDrag("convertCursor",1);
      }
   }
}
function advanceLevel(num)
{
   var i = 0;
   while(i < num)
   {
      stage++;
      stageticks += 100;
      stickmax++;
      if(stickrate > 20)
      {
         stickrate -= 20;
      }
      var stickmin = Math.max(0,stickmax - 15);
      if(stage > 9)
      {
         stickspeed += 0.1;
      }
      i++;
   }
}
function pauseGame()
{
   if(gamemode == 1)
   {
      paused._visible = 1;
      gamemode = 2;
      tick.stop();
      var stickLoopMax = Math.min(int(ticks / stickrate) + 1 + stickmin,stickmax);
      var i = stickmin;
      while(i < stickLoopMax)
      {
         with(eval("stickA" + i))
         {
            _visible = 0;
         }
         i++;
      }
   }
   else
   {
      paused._visible = 0;
      gamemode = 1;
      tick.play();
      var stickLoopMax = Math.min(int(ticks / stickrate) + 1 + stickmin,stickmax);
      var i = stickmin;
      while(i < stickLoopMax)
      {
         with(eval("stickA" + i))
         {
            _visible = 1;
         }
         i++;
      }
   }
}
function saveGame()
{
   myLSO = SharedObject.getLocal("xgencastle");
   if(myLSO.data.myObj == undefined)
   {
      trace("Saved Game");
   }
   else
   {
      trace("Overwrote Saved Game");
   }
   myObj = {};
   myObj.objArray = new Array(16);
   myObj.objArray[0] = converts;
   myObj.objArray[1] = archers;
   myObj.objArray[2] = craftsmen;
   myObj.objArray[3] = wizards;
   myObj.objArray[4] = temple;
   myObj.objArray[5] = archeryrange;
   myObj.objArray[6] = demolitionlab;
   myObj.objArray[7] = workshop;
   myObj.objArray[8] = manapool;
   myObj.objArray[9] = totalscore;
   myObj.objArray[10] = totalkills;
   myObj.objArray[11] = spendable;
   myObj.objArray[12] = armortotal;
   myObj.objArray[13] = stage;
   myObj.objArray[14] = armor;
   myObj.objArray[15] = mana;
   myLSO.data.myObj = myObj;
}
function loadGame()
{
   myLSO = SharedObject.getLocal("xgencastle");
   if(myLSO.data.myObj == undefined)
   {
      noGameSaved.gotoAndPlay(2);
      trace("No Saved Game");
   }
   else
   {
      trace("Loaded Game");
      converts = myLSO.data.myObj.objArray[0];
      archers = myLSO.data.myObj.objArray[1];
      craftsmen = myLSO.data.myObj.objArray[2];
      wizards = myLSO.data.myObj.objArray[3];
      temple = myLSO.data.myObj.objArray[4];
      archeryrange = myLSO.data.myObj.objArray[5];
      demolitionlab = myLSO.data.myObj.objArray[6];
      workshop = myLSO.data.myObj.objArray[7];
      manapool = myLSO.data.myObj.objArray[8];
      totalscore = myLSO.data.myObj.objArray[9];
      totalkills = myLSO.data.myObj.objArray[10];
      spendable = myLSO.data.myObj.objArray[11];
      armortotal = myLSO.data.myObj.objArray[12];
      tempstage = myLSO.data.myObj.objArray[13];
      armor = myLSO.data.myObj.objArray[14];
      mana = myLSO.data.myObj.objArray[15];
      advanceLevel(tempstage);
      gotoAndStop(30);
   }
}
function checkCode(pressedKey)
{
   var i = 0;
   while(i < 10)
   {
      keyBuffer[i] = keyBuffer[i + 1];
      i++;
   }
   keybuffer[10] = pressedKey;
   trace(pressedKey);
   str = "";
   var i = 0;
   while(i <= 10)
   {
      str += keyBuffer[i];
      i++;
   }
   codes = new Array();
   var i = 0;
   while(i < 20)
   {
      codes[i] = 0;
      i++;
   }
   codes[0] = "11511210897116116101114121";
   codes[1] = ooo("ÀÁÃÀÀÀÀÀÅÀÀÇÀÁÄÀÁÃÀÃÀÀÀÀ","ñ");
   codes[2] = ooo("ÈÈÀÀÀÀÀÁÀÀÉÀÁÀÀÀÅÀÀÇÀÀÄÀÀÆ","ñ");
   codes[3] = ooo("ÀÁÆÈÆÀÁÈÀÁÄÀÁÆÈÆÀÃÃÀÁÀÀÁÀÈÆ","ñ");
   codes[4] = ooo("ÀÁÀÀÁÈÀÀÀÀÁÉÀÁÄÀÀÇÀÁÄÀÀÀÀÀÀÀÅ","ñ");
   codes[5] = ooo("ÀÀÈÀÁÄÀÃÃÈÆÀÀÅÀÁÁÀÀÄÀÁÀ","ñ");
   codes[6] = ooo("ÈÈÀÀÀÀÁÉÀÀÀÀÀÄÀÀÄÀÀÆÀÀÄÈÆ","ñ");
   codes[7] = ooo("ÀÀÁÀÁÄÀÀÁÀÁÇÈÆÀÁÂ","ñ");
   codes[10] = ooo(ooo("1®1®1¯1®8®0®1®4®1ª1¯5®1®1®0®1®","ñn"),"ñ");
   var i = 0;
   while(i < codes[10].length)
   {
      codes[20] += int(codes[10].substring(i,i + 1));
      i++;
   }
   codes[20] = ooo("qpuqqpqprywqpyqqqqqwqquqpp",String.fromCharCode(codes[20] + 20));
   var i = 0;
   while(i < 21)
   {
      if(str.substr(str.length - codes[i].length,codes[i].length) == codes[i])
      {
         if(_root.sound == 1)
         {
            SFXcheat.gotoAndPlay(2);
         }
         warpToLevel((i + 1) * 10);
      }
      i++;
   }
}
function warpToLevel(num)
{
   advanceLevel(num);
   var i = 0;
   while(i < num)
   {
      spendable += i * 1000;
      converts++;
      stagespassed++;
      i++;
   }
   gotoAndStop(30);
}
function ooo(oooooooo, ooooooooo)
{
   oooooooooo = "";
   ooooooooooo = 0;
   i = 0;
   while(i < oooooooo.length)
   {
      oooooooooo += chr(oooooooo.charCodeAt(i) ^ ooooooooo.charCodeAt(ooooooooooo));
      ooooooooooo++;
      if(ooooooooooo == ooooooooo.length)
      {
         ooooooooooo = 0;
      }
      i++;
   }
   return oooooooooo;
}
_quality = "BEST";
fscommand("showmenu","false");
var sound = 1;
var qual = 1;
var maxSticks = 25;
var keyBuffer = new Array(11);
var passedStage = 0;
var ticks = 0;
var ticks2 = 0;
var convertticks = -1;
var converts = 0;
var archers = 0;
var craftsmen = 0;
var wizards = 0;
var kamikazee = 0;
var temple = 0;
var archeryrange = 0;
var demolitionlab = 0;
var workshop = 0;
var manapool = 0;
var mana = 0;
var manatotal = 0;
var spellmode = 0;
var score = 0;
var totalscore = 0;
var kills = 0;
var totalkills = 0;
var spendable = 0;
var dispscore = 0;
var dispkills = 0;
var armortotal = 1000;
var armor = armortotal;
var stage = 0;
var stageticks = 600;
var stickmax = 2;
var stickrate = 200;
var stickspeed = 1;
var stagespassed = 0;
var cloudvel = new Array();
var numA = 0;
var CASTLEGATE = 25;
var kamikazees = new Array();
var i = 0;
while(i < 5)
{
   kamikazees[i] = 0;
   i++;
}
stickA.prototype.move = function()
{
   with(eval("stickA" + this.num))
   {
      if(this.mode == -1)
      {
         this.xvel = 0;
         this.yvel = 0;
         this.x = -30;
         this.y = random(40) + 280;
         this.damage = 1;
         this.points = 60;
         this.xwalk = (random(10) / 10 + 1.5) * stickspeed;
         if(this.num > 9 && this.num < 15)
         {
            this.xwalk = (random(10) / 10 + 0.5) * stickspeed;
            this.damage = 3;
            this.points = 160;
         }
         if(this.num > 14 && this.num < 20)
         {
            this.xwalk = (random(20) / 10 + 2.5) * stickspeed;
            this.y = random(40) + 260;
            this.damage = 10;
            this.points = 400;
         }
         if(this.num > 19 && this.num < 25)
         {
            this.xwalk = (random(10) / 10 + 1.5) * stickspeed;
            this.damage = 1000;
            this.points = 250;
         }
         gotoAndStop(1);
         walk.gotoAndPlay(random(10));
         _x = this.x;
         _y = this.y;
         eval("stickA" + this.num).mynum = this.num;
         this.mode = 0;
      }
      else if(this.mode == 0)
      {
         _x += this.xwalk;
         if(_y - _x < CASTLEGATE)
         {
            if(this.num < 20)
            {
               _x = _y - 26;
               this.mode = 1;
               stop();
               gotoAndPlay(11);
            }
            else
            {
               if(_root.sound == 1)
               {
                  _parent.SFXbomb.gotoAndPlay(2);
               }
               gotoAndPlay(2);
               _parent.armor -= this.damage;
               this.mode = 9;
            }
         }
      }
      else if(this.mode == 1)
      {
         _parent.armor -= this.damage;
      }
      else if(this.mode == 3)
      {
         this.xp = _x;
         this.yp = _y;
         gotoAndStop(1);
         this.mode = 8;
      }
      else if(this.mode == 8)
      {
         if(_y > this.y + 20)
         {
            stopDrag();
            this.mode = 4;
         }
         this.xp = _x;
         this.yp = _y;
      }
      else if(this.mode == 4)
      {
         this.xvel = (_x - this.xp) / 3;
         this.yvel = (_y - this.yp) / 3;
         if(this.yvel < -10)
         {
            this.yvel = -10;
         }
         this.mode = 5;
      }
      else if(this.mode == 5)
      {
         this.yvel += 1;
         _x += this.xvel;
         _y += this.yvel;
         if(_x > 550)
         {
            _x = 550;
            this.xvel = 0;
         }
         if(_x < 0)
         {
            _x = 0;
            this.xvel /= -10;
         }
         if(_y > this.y)
         {
            _y = this.y;
            if(this.yvel + this.xvel > 22 && _y > 200)
            {
               if(_root.sound == 1)
               {
                  eval("_parent.SFXsplatter" + random(3)).gotoAndPlay(2);
               }
               _parent.kills++;
               _parent.score += this.points;
               this.counter = 0;
               this.mode = 9;
               gotoAndPlay(32);
            }
            else if(_x > 300 && _x < 520 && convertticks == -1 && temple == 1)
            {
               if(_root.sound == 1)
               {
                  _parent.SFXconvert.gotoAndPlay(2);
               }
               beam._visible = 1;
               convertticks = ticks + 200;
               _parent.score += 300;
               _x = -30;
               this.counter = 0;
               this.mode = 9;
            }
            else
            {
               if(this.num < 15 || this.num > 20)
               {
                  if(_root.sound == 1)
                  {
                     _parent.SFXfalldown.gotoAndPlay(2);
                  }
                  else if(_root.sound == 1)
                  {
                     _parent.SFXcollosus.gotoAndPlay(2);
                  }
               }
               this.counter = 0;
               this.mode = 6;
               gotoAndPlay(100);
            }
         }
      }
      else if(this.mode == 6)
      {
         this.counter++;
         if(this.counter > 20)
         {
            gotoAndStop(1);
            this.mode = 0;
         }
      }
      else if(this.mode == 9)
      {
         this.counter++;
         if(this.counter > 100)
         {
            this.mode = -1;
         }
      }
      else if(this.mode == 12)
      {
         _parent.kills++;
         _parent.score += this.points;
         this.counter = 0;
         if(this.num < 20)
         {
            gotoAndPlay(32);
         }
         else
         {
            gotoAndPlay(2);
         }
         this.mode = 9;
      }
   }
};
gameKeyListener = new Object();
Key.addListener(gameKeyListener);
gameKeyListener.onKeyDown = function()
{
   pressedKey = Key.getAscii();
   if(gamemode == 0)
   {
      checkCode(pressedKey);
   }
   else
   {
      if(pressedKey == 49 || pressedKey == 97)
      {
         selectSpell1();
      }
      if(pressedKey == 50 || pressedKey == 115)
      {
         selectSpell2();
      }
      if(pressedKey == 51 || pressedKey == 100)
      {
         selectSpell3();
      }
      if(pressedKey == 112)
      {
         pauseGame();
      }
   }
};
