class UI
{
   var _parent;
   var fadeID;
   var help_mc;
   var loadID;
   var menu_mc;
   var sb_mc;
   var scoreBoard;
   var stamina_bar_mc;
   var thisGame;
   var thisPlayer;
   var ui;
   var ui_mc;
   var fadeSpeed = 19;
   var helping = false;
   var sb_up = false;
   var localServer = "http://localhost/~alanrawkins/moka/games/do/";
   var remoteServer = "http://www.rawkins.com/games/do/";
   function UI(target_mc, g, p)
   {
      this.ui_mc = target_mc.attachMovie("ui","ui_mc",target_mc.getNextHighestDepth());
      this.ui_mc._x = 15;
      this.ui_mc._y = Stage.height - 30;
      this.stamina_bar_mc = this.ui_mc.stamina_bar_mc;
      this.thisGame = g;
      this.thisPlayer = p;
      this.ui_mc.feedback_mc.controls_mc.close_btn.onRelease = function()
      {
         trace("closed!");
      };
      this.ui_mc.pause_btn.g = this.thisGame;
      this.ui_mc.pause_btn.ui = this;
      this.ui_mc.pause_btn.onRelease = function()
      {
         this.ui.togglePause();
      };
      this.scoreBoard = new util.Scoreboard(this.ui_mc.menu_mc.sb_mc,this.remoteServer);
      this.menu_init();
   }
   function get_clip()
   {
      return this.ui_mc;
   }
   function set_stamina_bar()
   {
      this.stamina_bar_mc._yscale = this.thisPlayer.get_stamina();
   }
   function togglePause()
   {
      var _loc2_ = this.ui_mc.pause_btn;
      if(this.thisGame.paused)
      {
         this.thisGame.resumeGame();
         this.hide_menu();
      }
      else
      {
         this.thisGame.pauseGame();
         this.show_menu();
      }
   }
   function show_menu()
   {
      this.menu_mc._alpha = 0;
      this.ui_mc.menu_mc._visible = true;
      this.ui_mc.menu_mc.gotoAndPlay("start");
      clearInterval(this.fadeID);
      this.fadeID = setInterval(this,"fade_in",1,this.menu_mc);
   }
   function fade_in(target_mc)
   {
      target_mc._visible = true;
      if(target_mc._alpha >= 100)
      {
         clearInterval(this.fadeID);
      }
      else
      {
         target_mc._alpha += this.fadeSpeed;
      }
   }
   function fade_out(target_mc)
   {
      if(target_mc._alpha <= 0)
      {
         clearInterval(this.fadeID);
         target_mc._visible = false;
      }
      else
      {
         target_mc._alpha -= this.fadeSpeed;
      }
   }
   function hide_menu()
   {
      if(this.sb_up)
      {
         this.toggle_scores();
      }
      if(this.helping)
      {
         this.toggle_help();
      }
      clearInterval(this.fadeID);
      this.fadeID = setInterval(this,"fade_out",1,this.menu_mc);
   }
   function toggle_help()
   {
      var _loc2_ = this.ui_mc.help_mc;
      if(!this.helping)
      {
         _loc2_._x = 141;
         _loc2_._y = -361;
         this.helping = true;
         _loc2_._visible = true;
         clearInterval(this.fadeID);
         this.fadeID = setInterval(this,"fade_in",1,_loc2_);
      }
      else
      {
         _loc2_._x = -1000;
         _loc2_._y = -1000;
         this.helping = false;
         _loc2_._visible = false;
         clearInterval(this.fadeID);
         this.fadeID = setInterval(this,"fade_out",1,_loc2_);
      }
   }
   function toggle_scores()
   {
      trace("toggling scores");
      if(!this.sb_up)
      {
         this.sb_mc._x = -131;
         this.sb_mc._y = -65;
         this.sb_up = true;
         this.sb_mc._visible = true;
         clearInterval(this.loadID);
         this.scoreBoard.update();
         this.loadID = setInterval(this.scoreBoard,"update",3000);
      }
      else
      {
         this.sb_up = false;
         this.sb_mc._visible = false;
         this.sb_mc._x = -10000;
         this.sb_mc._y = -10900;
         clearInterval(this.loadID);
      }
   }
   function menu_init()
   {
      this.menu_mc = this.ui_mc.menu_mc;
      this.menu_mc._visible = false;
      this.help_mc = this.ui_mc.help_mc;
      this.help_mc._visible = false;
      this.sb_mc = this.ui_mc.menu_mc.sb_mc;
      this.sb_mc._visible = false;
      this.help_mc._alpha = this.menu_mc._alpha = 0;
      this.menu_mc.g = this.help_mc.g = this.sb_mc.g = this.thisGame;
      this.menu_mc.ui = this.help_mc.ui = this.sb_mc.ui = this;
      var _loc2_ = this.menu_mc.newgame_btn;
      var _loc5_ = this.menu_mc.viewscores_btn;
      var _loc4_ = this.menu_mc.howtoplay_btn;
      var _loc3_ = this.menu_mc.resume_btn;
      _loc2_.onRelease = function()
      {
         this._parent.ui.togglePause();
         this._parent.g.startGame();
      };
      _loc5_.onRelease = function()
      {
         this._parent.ui.toggle_scores();
      };
      _loc4_.onRelease = function()
      {
         this._parent.ui.toggle_help();
      };
      _loc3_.onRelease = function()
      {
         this._parent.ui.togglePause();
      };
      this.menu_mc.close_btn.onRelease = function()
      {
         this._parent.ui.togglePause();
      };
      this.help_mc.close_btn.onRelease = function()
      {
         this._parent.ui.toggle_help();
      };
      this.sb_mc.close_btn.onRelease = function()
      {
         this._parent.ui.toggle_scores();
      };
   }
}
