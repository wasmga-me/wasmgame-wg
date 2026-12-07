class CubeField
{
   var cubeHalfSize;
   var cubeSize;
   var cubes;
   var highSurface;
   var idlePattern;
   var lowSurface;
   var patterns;
   var projection;
   var styleSet;
   var toNextGen;
   var Speed = 60;
   var SpeedTarget = CubeField.prototype.Speed;
   var patternWidth = 7;
   var minWidth = 4;
   var density = 0.35;
   var maxDensity = 0.7;
   var invincibleTime = 0;
   var save = true;
   var shipZ = 200;
   var shipHalfLength = 80;
   var shipHalfWidth = 13;
   var acceleration = 5;
   var drag = 0.88;
   var round = -1;
   var XVelocity = 0;
   var style = -1;
   var xOffset = 0;
   var pattern = 0;
   var blur = 0;
   var GenerationRate = 0;
   var MaxCubeGeneration = 0;
   var generationWidth = 0;
   var GroundHeight = 0;
   var FarPlane = 0;
   var NearPlane = 0;
   var Paused = false;
   var Idle = true;
   var Dead = false;
   function CubeField(projection, lowSurface, highSurface, cubeSize)
   {
      this.projection = projection;
      this.lowSurface = lowSurface;
      this.highSurface = highSurface;
      this.cubeSize = cubeSize;
      this.cubeHalfSize = cubeSize / 2;
      this.cubes = new Queue();
      this.generationWidth = projection.ViewWidth / cubeSize * 12;
      var _loc10_ = new FaceStyle(16750848,0);
      var _loc3_ = new FaceStyle(0,0);
      var _loc2_ = new FaceStyle(-1,65280);
      var _loc7_ = new FaceStyle(16751616,0);
      var _loc5_ = new FaceStyle(16725504,0);
      var _loc4_ = new FaceStyle(16763904,0);
      var _loc6_ = new FaceStyle(16724588,16777215);
      this.styleSet = new Array(new Array(new Array(_loc5_,_loc5_,_loc5_,_loc5_),new Array(_loc4_,_loc4_,_loc4_,_loc4_),new Array(_loc7_,_loc7_,_loc7_,_loc7_)),new Array(new Array(_loc2_,_loc2_,_loc2_,_loc2_)),new Array(new Array(_loc3_,_loc3_,_loc3_,_loc3_)),new Array(new Array(_loc6_,_loc6_,_loc6_,_loc6_)));
      this.idlePattern = new SpecialRandomCubes(0,cubeSize,this.generationWidth,5,0.2,2,5);
      this.generatePatterns();
      this.nextStyle();
      this.SetIdle();
   }
   function generatePatterns()
   {
      this.SpeedTarget += 15;
      if(this.density < this.maxDensity || this.patternWidth > this.minWidth)
      {
         if(this.density < this.maxDensity && (Math.random() < 0.5 || this.patternWidth >= this.minWidth))
         {
            this.density += 0.1;
         }
         else
         {
            this.patternWidth--;
         }
      }
      else
      {
         this.SpeedTarget += 10;
      }
      this.updateAccel();
      this.round++;
      if(this.round > 0)
      {
         _root.speedUp.Show();
      }
      this.patterns = new Array(new IntakePattern(20,this.cubeSize,35,this.patternWidth),new HallPattern(30,this.cubeSize,this.patternWidth),new Space(10,this.cubeSize),new RandomCubes(120,this.cubeSize,this.generationWidth,5,this.density - 0.02,4,15),new IntakePattern(20,this.cubeSize,35,this.patternWidth),new DiamondPattern(24,this.cubeSize,this.patternWidth,0.5),new DiamondPattern(30,this.cubeSize,this.patternWidth,0.5),new DiamondPattern(24,this.cubeSize,this.patternWidth,0.5),new Space(15,this.cubeSize),new RandomCubes(70,this.cubeSize,this.generationWidth,5,this.density,4,15),new IntakePattern(20,this.cubeSize,35,this.patternWidth),new CurvePattern(55,this.cubeSize,7,this.patternWidth),new CurvePattern(55,this.cubeSize,9,this.patternWidth),new CurvePattern(55,this.cubeSize,7,this.patternWidth),new Space(15,this.cubeSize),new RandomCubes(100,this.cubeSize,this.generationWidth,5,this.density + 0.02,4,15));
   }
   function Begin()
   {
      if(this.Dead)
      {
         this.Dead = false;
         this.cubes.Clear();
         _root.lowSurface.filters = new Array();
         _root.highSurface.filters = new Array();
         _root.background.filters = new Array();
      }
      this.xOffset = 0;
      this.Idle = false;
      this.invincibleTime = 24;
      this.SpeedTarget = 100;
      this.updateAccel();
      _root.highSurface._alpha = _root.lowSurface._alpha = 100;
      this.patternWidth = 7;
      this.density = 0.3;
      this.round = -1;
      this.style = -1;
      this.generatePatterns();
      this.pattern = 0;
      this.nextStyle();
   }
   function SetIdle()
   {
      this.Idle = true;
      this.SpeedTarget = 60;
      _root.Score = 0;
      _root.mainMenu._visible = true;
      _root.lowSurface.filters = new Array();
      _root.highSurface.filters = new Array();
      _root.background.filters = new Array();
      this.cubes.Clear();
   }
   function updateAccel()
   {
      this.acceleration = this.SpeedTarget / 13;
   }
   function Update()
   {
      var _loc8_;
      var _loc3_;
      var _loc9_;
      var _loc6_;
      var _loc5_;
      var _loc4_;
      if(this.Dead)
      {
         if(_root.highSurface._alpha <= 0)
         {
            _root.highSurface._alpha = _root.lowSurface._alpha = 100;
            this.Dead = false;
            this.SetIdle();
         }
         _root.highSurface._alpha = _root.lowSurface._alpha -= 6;
      }
      else
      {
         if(this.Idle)
         {
            this.XVelocity /= 2;
         }
         else
         {
            if(this.Paused)
            {
               return undefined;
            }
            if(Key.isDown(39))
            {
               this.XVelocity -= this.acceleration;
            }
            if(Key.isDown(37))
            {
               this.XVelocity += this.acceleration;
            }
            this.XVelocity *= this.drag;
         }
         _loc8_ = this.XVelocity * 25 / (this.acceleration * this.acceleration);
         this.lowSurface._rotation = _loc8_;
         this.highSurface._rotation = _loc8_;
         if(_root.background.Rotate)
         {
            _root.background._rotation = _loc8_;
         }
         this.xOffset += this.XVelocity;
         this.Speed += (this.SpeedTarget - this.Speed) / 2;
         if(Math.abs(this.SpeedTarget - this.Speed) < 2)
         {
            this.Speed = this.SpeedTarget;
         }
         _loc3_ = this.cubes.First;
         while(_loc3_ != null)
         {
            _loc3_.Data.Position.Z -= this.Speed;
            _loc3_.Data.Position.X += this.XVelocity;
            _loc3_.Data.Alpha = Math.min(_loc3_.Data.Alpha + this.Speed / 8,100);
            if(_loc3_.Data.Position.Z <= this.NearPlane)
            {
               this.cubes.Dequeue();
            }
            _loc3_ = _loc3_.Next;
         }
         this.toNextGen -= this.Speed;
         if(this.Idle)
         {
            _loc9_ = this.idlePattern;
         }
         else
         {
            _loc9_ = this.patterns[this.pattern];
         }
         if(this.toNextGen <= 0)
         {
            this.toNextGen = this.cubeSize * _loc9_.GenerationDistance;
            if(this.patterns[this.pattern].Done())
            {
               if(this.patterns[this.pattern].ClearOffset)
               {
                  this.xOffset = 0;
               }
               if(++this.pattern == this.patterns.length)
               {
                  this.generatePatterns();
                  this.pattern = 0;
               }
               if(this.pattern == 1 && this.round != 0)
               {
                  this.nextStyle();
               }
            }
            _loc6_ = _loc9_.Generate(this.xOffset);
            _loc5_ = 0;
            while(_loc5_ < _loc6_.length)
            {
               _loc4_ = Model.Cube(this.cubeSize,this.projection,this.lowSurface,this.getStyle());
               _loc4_.Position.X = _loc6_[_loc5_];
               _loc4_.Position.Y = this.GroundHeight;
               _loc4_.Position.Z = this.FarPlane;
               this.cubes.Enqueue(_loc4_);
               _loc5_ = _loc5_ + 1;
            }
         }
      }
      this.invincibleTime--;
      this.lowSurface.clear();
      this.highSurface.clear();
      _loc3_ = this.cubes.Last;
      while(_loc3_ != null)
      {
         if(Math.abs(_loc3_.Data.Position.X) < (this.cubeSize + this.projection.ViewWidth) / 2 + this.projection.TanU * _loc3_.Data.Position.Z)
         {
            if(_loc3_.Data.Position.Z < this.shipZ + this.shipHalfLength)
            {
               if(this.invincibleTime < 0 && !this.Dead && !this.Idle && _loc3_.Data.Position.Z > this.shipZ - this.shipHalfLength && Math.abs(_loc3_.Data.Position.X) < this.shipHalfWidth + this.cubeHalfSize)
               {
                  this.Dead = true;
                  this.blur = 0;
                  _root.TopScore = Math.max(_root.Score,_root.TopScore);
                  _root.hso.data.TopScore = _root.TopScore;
                  _root.ship.Fade();
               }
               if(_loc3_.Data.Position.Z < this.shipZ)
               {
                  _loc3_.Data.Surface = this.highSurface;
               }
            }
            _loc3_.Data.Draw();
         }
         _loc3_ = _loc3_.Prev;
      }
      var _loc7_;
      if(this.Dead)
      {
         this.blur += 1;
         _loc7_ = new Array(1);
         _loc7_[0] = new flash.filters.BlurFilter(this.blur,this.blur,1);
         _root.lowSurface.filters = _loc7_;
         _root.highSurface.filters = _loc7_;
         _root.background.filters = _loc7_;
      }
   }
   function getStyle()
   {
      return this.styleSet[this.style][Math.floor(Math.random() * this.styleSet[this.style].length)];
   }
   function nextStyle()
   {
      this.style = (this.style + 1) % this.styleSet.length;
      _root.background.gotoAndStop(this.style + 1);
      if(this.style == 1)
      {
         _root.score.distanceText.textColor = 16777215;
      }
      else
      {
         _root.score.distanceText.textColor = 0;
      }
      var _loc3_ = this.cubes.First;
      while(_loc3_ != null)
      {
         _loc3_.Data.Styles = this.getStyle();
         _loc3_ = _loc3_.Next;
      }
   }
   static function CompareCubes(a, b)
   {
      var _loc2_ = Math.abs(a.Position.X);
      var _loc1_ = Math.abs(b.Position.X);
      if(_loc2_ == _loc1_)
      {
         return 0;
      }
      if(_loc2_ < _loc1_)
      {
         return 1;
      }
      return -1;
   }
}
