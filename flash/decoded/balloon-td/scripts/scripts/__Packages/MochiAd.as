var §\x01§ = 869;
var §\x0f§ = 1;
class MochiAd
{
   var _callbacks;
   var _endpoint;
   var _id;
   var _mochiad_bar;
   var _mochiad_ctr;
   var _parent;
   var _queue;
   var _url;
   var doSend;
   var fadeFunction;
   var fadeout_start;
   var fadeout_time;
   var last_pcnt;
   var mc;
   var onEnterFrame;
   var server_control;
   var started;
   function MochiAd()
   {
   }
   static function showPreloaderAd(options)
   {
      var _loc29_ = {clip:_root,ad_timeout:3000,fadeout_time:250,regpt:"o",method:"showPreloaderAd",color:16747008,background:16777161,outline:13994812};
      options = _parseOptions(options,_loc29_);
      var _loc15_ = options.clip;
      var _loc25_ = 11000;
      var _loc28_ = options.ad_timeout;
      delete options.ad_timeout;
      var fadeout_time = options.fadeout_time;
      delete options.fadeout_time;
      if(!load(options))
      {
         return undefined;
      }
      _loc15_.stop();
      var mc = _loc15_._mochiad;
      mc.onUnload = function()
      {
         this._parent.play();
      };
      var _loc16_ = _getRes(options);
      var _loc5_ = _loc16_[0];
      var _loc14_ = _loc16_[1];
      mc._x = _loc5_ * 0.5;
      mc._y = _loc14_ * 0.5;
      var chk = mc.createEmptyMovieClip("_mochiad_wait",3);
      chk._x = _loc5_ * -0.5;
      chk._y = _loc14_ * -0.5;
      var _loc8_ = chk.createEmptyMovieClip("_mochiad_bar",4);
      _loc8_._x = 10;
      _loc8_._y = _loc14_ - 20;
      var _loc24_ = options.color;
      delete options.color;
      var _loc21_ = options.background;
      delete options.background;
      var _loc26_ = options.outline;
      delete options.outline;
      var _loc6_ = _loc8_.createEmptyMovieClip("_outline",1);
      _loc6_.beginFill(_loc21_);
      _loc6_.moveTo(0,0);
      _loc6_.lineTo(_loc5_ - 20,0);
      _loc6_.lineTo(_loc5_ - 20,10);
      _loc6_.lineTo(0,10);
      _loc6_.lineTo(0,0);
      _loc6_.endFill();
      var _loc4_ = _loc8_.createEmptyMovieClip("_inside",2);
      _loc4_.beginFill(_loc24_);
      _loc4_.moveTo(0,0);
      _loc4_.lineTo(_loc5_ - 20,0);
      _loc4_.lineTo(_loc5_ - 20,10);
      _loc4_.lineTo(0,10);
      _loc4_.lineTo(0,0);
      _loc4_.endFill();
      _loc4_._xscale = 0;
      var _loc7_ = _loc8_.createEmptyMovieClip("_outline",3);
      _loc7_.lineStyle(0,_loc26_,100);
      _loc7_.moveTo(0,0);
      _loc7_.lineTo(_loc5_ - 20,0);
      _loc7_.lineTo(_loc5_ - 20,10);
      _loc7_.lineTo(0,10);
      _loc7_.lineTo(0,0);
      chk.ad_msec = _loc25_;
      chk.ad_timeout = _loc28_;
      chk.started = getTimer();
      chk.showing = false;
      chk.last_pcnt = 0;
      chk.fadeout_time = fadeout_time;
      chk.fadeFunction = function()
      {
         var _loc2_ = 100 * (1 - (getTimer() - this.fadeout_start) / this.fadeout_time);
         var _loc3_;
         if(_loc2_ > 0)
         {
            this._parent._alpha = _loc2_;
         }
         else
         {
            _loc3_ = this._parent._parent;
            unload(_loc3_);
            delete this.onEnterFrame;
         }
      };
      mc.lc.adjustProgress = function(msec)
      {
         var _loc2_ = this.mc._mochiad_wait;
         _loc2_.server_control = true;
         _loc2_.started = getTimer();
         _loc2_.ad_msec = msec;
      };
      chk.onEnterFrame = function()
      {
         var _loc6_ = this._parent._parent;
         var _loc12_ = this._parent._mochiad_ctr;
         var _loc5_ = getTimer() - this.started;
         var _loc3_ = false;
         var _loc4_ = _loc6_.getBytesTotal();
         var _loc8_ = _loc6_.getBytesLoaded();
         var _loc10_ = 100 * _loc8_ / _loc4_;
         var _loc11_ = 100 * _loc5_ / chk.ad_msec;
         var _loc9_ = this._mochiad_bar._inside;
         var _loc2_ = Math.min(100,Math.min(_loc10_ || 0,_loc11_));
         _loc2_ = Math.max(this.last_pcnt,_loc2_);
         this.last_pcnt = _loc2_;
         _loc9_._xscale = _loc2_;
         var _loc7_;
         if(!chk.showing)
         {
            _loc7_ = _loc12_.getBytesTotal();
            if(_loc7_ > 0 || typeof _loc7_ == "undefined")
            {
               chk.showing = true;
               chk.started = getTimer();
            }
            else if(_loc5_ > chk.ad_timeout)
            {
               _loc3_ = true;
            }
         }
         if(_loc5_ > chk.ad_msec)
         {
            _loc3_ = true;
         }
         if(_loc4_ > 0 && _loc8_ >= _loc4_ && _loc3_)
         {
            if(this.server_control)
            {
               delete this.onEnterFrame;
            }
            else
            {
               this.fadeout_start = getTimer();
               this.onEnterFrame = chk.fadeFunction;
            }
         }
      };
   }
   static function showTimedAd(options)
   {
      var _loc15_ = {clip:_root,ad_timeout:2000,fadeout_time:250,regpt:"o",method:"showTimedAd"};
      options = _parseOptions(options,_loc15_);
      var _loc6_ = options.clip;
      var _loc12_ = 11000;
      var _loc14_ = options.ad_timeout;
      delete options.ad_timeout;
      var fadeout_time = options.fadeout_time;
      delete options.fadeout_time;
      if(!load(options))
      {
         return undefined;
      }
      _loc6_.stop();
      var mc = _loc6_._mochiad;
      mc.onUnload = function()
      {
         this._parent.play();
      };
      var _loc7_ = _getRes(options);
      var _loc16_ = _loc7_[0];
      var _loc13_ = _loc7_[1];
      mc._x = _loc16_ * 0.5;
      mc._y = _loc13_ * 0.5;
      var chk = mc.createEmptyMovieClip("_mochiad_wait",3);
      chk.ad_msec = _loc12_;
      chk.ad_timeout = _loc14_;
      chk.started = getTimer();
      chk.showing = false;
      chk.fadeout_time = fadeout_time;
      chk.fadeFunction = function()
      {
         var _loc2_ = 100 * (1 - (getTimer() - this.fadeout_start) / this.fadeout_time);
         var _loc3_;
         if(_loc2_ > 0)
         {
            this._parent._alpha = _loc2_;
         }
         else
         {
            _loc3_ = this._parent._parent;
            unload(_loc3_);
            delete this.onEnterFrame;
         }
      };
      mc.lc.adjustProgress = function(msec)
      {
         var _loc2_ = this.mc._mochiad_wait;
         _loc2_.server_control = true;
         _loc2_.started = getTimer();
         _loc2_.ad_msec = msec - 250;
      };
      chk.onEnterFrame = function()
      {
         var _loc5_ = this._parent._mochiad_ctr;
         var _loc4_ = getTimer() - this.started;
         var _loc2_ = false;
         var _loc3_;
         if(!chk.showing)
         {
            _loc3_ = _loc5_.getBytesTotal();
            if(_loc3_ > 0 || typeof _loc3_ == "undefined")
            {
               chk.showing = true;
               chk.started = getTimer();
            }
            else if(_loc4_ > chk.ad_timeout)
            {
               _loc2_ = true;
            }
         }
         if(_loc4_ > chk.ad_msec)
         {
            _loc2_ = true;
         }
         if(_loc2_)
         {
            if(this.server_control)
            {
               delete this.onEnterFrame;
            }
            else
            {
               this.fadeout_start = getTimer();
               this.onEnterFrame = this.fadeFunction;
            }
         }
      };
   }
   static function _allowDomains(server)
   {
      var _loc1_ = server.split("/")[2].split(":")[0];
      if(System.security)
      {
         if(System.security.allowDomain)
         {
            System.security.allowDomain("*");
            System.security.allowDomain(_loc1_);
         }
         if(System.security.allowInsecureDomain)
         {
            System.security.allowInsecureDomain("*");
            System.security.allowInsecureDomain(_loc1_);
         }
      }
      return _loc1_;
   }
   static function _loadCommunicator(options)
   {
      var _loc25_ = {clip:_root,com_server:"http://x.mochiads.com/com/1/",method:"loadCommunicator",depth:10337,id:"_UNKNOWN_"};
      options = _parseOptions(options,_loc25_);
      options.swfv = options.clip.getSWFVersion() || 6;
      options.mav = "1.4";
      var _loc18_ = options.clip;
      var _loc20_ = "_mochiad_com_" + options.id;
      if(!_isNetworkAvailable())
      {
         return null;
      }
      if(_loc18_[_loc20_])
      {
         return _loc18_[_loc20_].lc;
      }
      var _loc21_ = options.com_server + options.id;
      _allowDomains(_loc21_);
      delete options.id;
      delete options.com_server;
      var _loc24_ = options.depth;
      delete options.depth;
      var _loc17_ = _loc18_.createEmptyMovieClip(_loc20_,_loc24_);
      var _loc11_ = _loc17_.createEmptyMovieClip("_mochiad_com",1);
      for(var _loc15_ in options)
      {
         _loc11_[_loc15_] = options[_loc15_];
      }
      var _loc6_ = new LocalConnection();
      var _loc16_ = ["",Math.floor(new Date().getTime()),random(999999)].join("_");
      _loc6_.mc = _loc17_;
      _loc6_.name = _loc16_;
      _loc6_.allowDomain = function(d)
      {
         return true;
      };
      _loc6_.allowInsecureDomain = _loc6_.allowDomain;
      _loc6_.connect(_loc16_);
      _loc17_.lc = _loc6_;
      _loc11_.lc = _loc16_;
      _loc6_._id = 0;
      _loc6_._queue = [];
      _loc6_.rpcResult = function(cb)
      {
         cb = parseInt(cb);
         var _loc4_ = this._callbacks[cb];
         if(!_loc4_)
         {
            return undefined;
         }
         delete this._callbacks[cb];
         var _loc5_ = [];
         var _loc3_ = 2;
         while(_loc3_ < _loc4_.length)
         {
            _loc5_.push(_loc4_[_loc3_]);
            _loc3_ = _loc3_ + 1;
         }
         _loc3_ = 1;
         while(_loc3_ < arguments.length)
         {
            _loc5_.push(arguments[_loc3_]);
            _loc3_ = _loc3_ + 1;
         }
         var _loc6_ = _loc4_[1];
         var _loc7_ = _loc4_[0];
         if(_loc7_ && typeof _loc6_ == "string")
         {
            _loc6_ = _loc7_[_loc6_];
         }
         if(_loc6_)
         {
            _loc6_.apply(_loc7_,_loc5_);
         }
      };
      _loc6_._didConnect = function(endpoint)
      {
         this._endpoint = endpoint;
         var _loc4_ = this._queue;
         delete this._queue;
         var _loc5_ = this.doSend;
         var _loc2_ = 0;
         var _loc3_;
         while(_loc2_ < _loc4_.length)
         {
            _loc3_ = _loc4_[_loc2_];
            _loc5_.apply(this,_loc3_);
            _loc2_ = _loc2_ + 1;
         }
      };
      _loc6_.doSend = function(args, cbobj, cbfn)
      {
         var _loc4_;
         var _loc3_;
         if(this._endpoint == null)
         {
            _loc4_ = [];
            _loc3_ = 0;
            while(_loc3_ < arguments.length)
            {
               _loc4_.push(arguments[_loc3_]);
               _loc3_ = _loc3_ + 1;
            }
            this._queue.push(_loc4_);
            return undefined;
         }
         this._id += 1;
         var _loc5_ = this._id;
         if(cbfn === undefined || cbfn === null)
         {
            cbfn = cbobj;
         }
         this._callbacks[_loc5_] = [cbobj,cbfn];
         var _loc7_ = new LocalConnection();
         var _loc9_ = _loc7_.send(this._endpoint,"rpc",_loc5_,args);
      };
      _loc6_._callbacks = {};
      _loc6_._callbacks[0] = [_loc6_,"_didConnect"];
      _loc11_.st = getTimer();
      _loc11_.loadMovie(_loc21_ + ".swf","POST");
      return _loc6_;
   }
   static function fetchHighScores(options, callbackObj, callbackMethod)
   {
      var _loc1_ = _loadCommunicator({id:options.id});
      if(!_loc1_)
      {
         return false;
      }
      var _loc4_ = ["fetchHighScores",options];
      _loc1_.doSend(["fetchHighScores",options],callbackObj,callbackMethod);
      return true;
   }
   static function sendHighScore(options, callbackObj, callbackMethod)
   {
      var _loc1_ = _loadCommunicator({id:options.id});
      if(!_loc1_)
      {
         return false;
      }
      var _loc4_ = ["sendHighScore",options];
      _loc1_.doSend(["sendHighScore",options],callbackObj,callbackMethod);
      return true;
   }
   static function load(options)
   {
      var _loc13_ = {clip:_root,server:"http://x.mochiads.com/srv/1/",method:"load",depth:10333,id:"_UNKNOWN_"};
      options = _parseOptions(options,_loc13_);
      options.swfv = options.clip.getSWFVersion() || 6;
      options.mav = "1.4";
      var _loc7_ = options.clip;
      if(!_isNetworkAvailable())
      {
         return null;
      }
      if(_loc7_._mochiad_loaded)
      {
         return null;
      }
      var _loc12_ = options.depth;
      delete options.depth;
      var _loc6_ = _loc7_.createEmptyMovieClip("_mochiad",_loc12_);
      var _loc11_ = _getRes(options);
      options.res = _loc11_[0] + "x" + _loc11_[1];
      options.server += options.id;
      delete options.id;
      _loc7_._mochiad_loaded = true;
      var _loc4_ = _loc6_.createEmptyMovieClip("_mochiad_ctr",1);
      for(var _loc8_ in options)
      {
         _loc4_[_loc8_] = options[_loc8_];
      }
      if(_loc7_._url.indexOf("http") != 0)
      {
         options.no_page = true;
      }
      var _loc10_ = _loc4_.server;
      delete _loc4_.server;
      var _loc14_ = _allowDomains(_loc10_);
      _loc6_.onEnterFrame = function()
      {
         if(this._mochiad_ctr._url != this._url)
         {
            this.onEnterFrame = function()
            {
               if(!this._mochiad_ctr)
               {
                  delete this.onEnterFrame;
                  unload(this._parent);
               }
            };
         }
      };
      var _loc5_ = new LocalConnection();
      var _loc9_ = ["",Math.floor(new Date().getTime()),random(999999)].join("_");
      _loc5_.mc = _loc6_;
      _loc5_.name = _loc9_;
      _loc5_.hostname = _loc14_;
      _loc5_.allowDomain = function(d)
      {
         return true;
      };
      _loc5_.allowInsecureDomain = _loc5_.allowDomain;
      _loc5_.connect(_loc9_);
      _loc6_.lc = _loc5_;
      _loc4_.lc = _loc9_;
      _loc4_.st = getTimer();
      _loc4_.loadMovie(_loc10_ + ".swf","POST");
      return _loc6_;
   }
   static function unload(clip)
   {
      if(typeof clip == "undefined")
      {
         clip = _root;
      }
      if(clip.clip && clip.clip._mochiad)
      {
         clip = clip.clip;
      }
      if(!clip._mochiad)
      {
         return false;
      }
      clip._mochiad.removeMovieClip();
      delete clip._mochiad_loaded;
      delete clip._mochiad;
      return true;
   }
   static function _isNetworkAvailable()
   {
      var _loc1_;
      if(System.security)
      {
         _loc1_ = System.security;
         if(_loc1_.sandboxType == "localWithFile")
         {
            return false;
         }
      }
      return true;
   }
   static function _getRes(options)
   {
      var _loc3_ = options.clip.getBounds();
      var _loc2_ = 0;
      var _loc1_ = 0;
      var _loc4_;
      if(typeof options.res != "undefined")
      {
         _loc4_ = options.res.split("x");
         _loc2_ = parseFloat(_loc4_[0]);
         _loc1_ = parseFloat(_loc4_[1]);
      }
      else
      {
         _loc2_ = _loc3_.xMax - _loc3_.xMin;
         _loc1_ = _loc3_.yMax - _loc3_.yMin;
      }
      if(_loc2_ == 0 || _loc1_ == 0)
      {
         _loc2_ = Stage.width;
         _loc1_ = Stage.height;
      }
      return [_loc2_,_loc1_];
   }
   static function _parseOptions(options, defaults)
   {
      var _loc4_ = {};
      for(var _loc8_ in defaults)
      {
         _loc4_[_loc8_] = defaults[_loc8_];
      }
      if(options)
      {
         for(_loc8_ in options)
         {
            _loc4_[_loc8_] = options[_loc8_];
         }
      }
      var _loc5_;
      var _loc2_;
      var _loc3_;
      if(_root.mochiad_options)
      {
         _loc5_ = _root.mochiad_options.split("&");
         _loc2_ = 0;
         while(_loc2_ < _loc5_.length)
         {
            _loc3_ = _loc5_[_loc2_].split("=");
            _loc4_[unescape(_loc3_[0])] = unescape(_loc3_[1]);
            _loc2_ = _loc2_ + 1;
         }
      }
      return _loc4_;
   }
}
